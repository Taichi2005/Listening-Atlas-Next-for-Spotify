//! Recover playlist metadata from a user-selected Account ZIP without ever
//! replacing playlist items or any other profile data. Legacy databases did
//! not save names, empty lists or necessarily a ZIP digest; ordered normalized
//! item equality is evidence, not verification of the Spotify account.
use super::{archive, check, normalize, sql, R};
use rusqlite::{types::ValueRef, Connection, OptionalExtension, TransactionBehavior};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{path::Path, sync::atomic::AtomicBool};

const MAX_ITEMS: u64 = 2_000_000;
const STAGE:&str="CREATE TEMP TABLE atlas_playlist_refresh_items(list_id INTEGER NOT NULL,uri TEXT,title TEXT,artist TEXT,album TEXT,added_date TEXT);
    CREATE TEMP TABLE atlas_playlist_refresh_lists(list_id INTEGER PRIMARY KEY,name TEXT,uri TEXT);
    CREATE TEMP TABLE atlas_playlist_refresh_existing(list_id INTEGER PRIMARY KEY,name TEXT,uri TEXT);
    CREATE TEMP TABLE atlas_playlist_refresh_restore(list_id INTEGER PRIMARY KEY);";
const DROP_STAGE: &str = "DROP TABLE temp.atlas_playlist_refresh_restore;
    DROP TABLE temp.atlas_playlist_refresh_existing;
    DROP TABLE temp.atlas_playlist_refresh_lists;
    DROP TABLE temp.atlas_playlist_refresh_items;";

pub(crate) fn init(c: &Connection) -> R<()> {
    sql(c.execute_batch("CREATE TABLE IF NOT EXISTS main.playlist_lists(list_id INTEGER PRIMARY KEY,name TEXT,uri TEXT);
        CREATE INDEX IF NOT EXISTS main.playlist_list_id ON playlist_items(list_id);
        CREATE TABLE IF NOT EXISTS main.playlist_origin(singleton INTEGER PRIMARY KEY CHECK(singleton=1),digest TEXT NOT NULL);"))
}
fn valid_digest(x: &str) -> bool {
    x.len() == 64
        && x.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
/// A local receipt only: never retain the path, ZIP or raw JSON. A restored
/// legacy origin certifies the selected bytes were accepted, not that the
/// original historical archive or account identity was machine verified.
pub(super) fn record_initial(c: &Connection, digest: &str) -> R<()> {
    if !valid_digest(digest) {
        return Err(archive::invalid());
    }
    sql(c.execute(
        "INSERT INTO main.playlist_origin(singleton,digest) VALUES(1,?1)",
        [digest],
    ))?;
    Ok(())
}
fn table(c: &Connection, name: &str) -> R<bool> {
    sql(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.sqlite_master WHERE type='table' AND name=?1)",
        [name],
        |r| r.get(0),
    ))
}
fn count(c: &Connection, q: &str) -> R<i64> {
    sql(c.query_row(q, [], |r| r.get(0)))
}
fn has_origin(c: &Connection) -> R<Option<String>> {
    if !table(c, "playlist_origin")? {
        return Ok(None);
    }
    sql(c
        .query_row(
            "SELECT digest FROM main.playlist_origin WHERE singleton=1",
            [],
            |r| r.get(0),
        )
        .optional())
}
fn known_account_receipt(c: &Connection, digest: &str) -> R<bool> {
    if !table(c, "history_update_receipts")? {
        return Ok(false);
    }
    sql(c.query_row("SELECT EXISTS(SELECT 1 FROM main.history_update_receipts WHERE source='account' AND digest=?1)",[digest],|r|r.get(0)))
}
fn hex(h: Sha256) -> String {
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
fn hash_rows(c: &Connection, h: &mut Sha256, q: &str, cancel: &AtomicBool) -> R<()> {
    h.update(q.as_bytes());
    let mut st = sql(c.prepare(q))?;
    let width = st.column_count();
    let mut rows = sql(st.query([]))?;
    let mut n = 0u64;
    while let Some(row) = sql(rows.next())? {
        if n % 1024 == 0 {
            check(cancel)?;
        }
        n += 1;
        h.update([0xfe]);
        for i in 0..width {
            match sql(row.get_ref(i))? {
                ValueRef::Null => h.update([0]),
                ValueRef::Integer(x) => {
                    h.update([1]);
                    h.update(x.to_le_bytes());
                }
                ValueRef::Real(x) => {
                    h.update([2]);
                    h.update(x.to_bits().to_le_bytes());
                }
                ValueRef::Text(x) => {
                    h.update([3]);
                    h.update((x.len() as u64).to_le_bytes());
                    h.update(x);
                }
                ValueRef::Blob(x) => {
                    h.update([4]);
                    h.update((x.len() as u64).to_le_bytes());
                    h.update(x);
                }
            }
        }
    }
    h.update(n.to_le_bytes());
    check(cancel)
}
fn generation(
    c: &Connection,
    has_meta: bool,
    has_origin_table: bool,
    cancel: &AtomicBool,
) -> R<String> {
    let mut h = Sha256::new();
    h.update(b"atlas-playlist-metadata-refresh-v1");
    hash_rows(
        c,
        &mut h,
        "SELECT kind FROM main.sources ORDER BY kind",
        cancel,
    )?;
    hash_rows(c,&mut h,"SELECT rowid,list_id,uri,title,artist,album,added_date FROM main.playlist_items ORDER BY rowid",cancel)?;
    h.update([u8::from(has_meta), u8::from(has_origin_table)]);
    if has_meta {
        hash_rows(
            c,
            &mut h,
            "SELECT list_id,name,uri FROM main.playlist_lists ORDER BY list_id",
            cancel,
        )?;
    }
    if has_origin_table {
        hash_rows(
            c,
            &mut h,
            "SELECT singleton,digest FROM main.playlist_origin ORDER BY singleton",
            cancel,
        )?;
    }
    Ok(hex(h))
}
// Compare all six normalized columns in original item order. A set/IN test
// could accidentally erase duplicate multiplicity or swap two playlists.
// Rowid numbers themselves can differ due to older databases, so compare the
// ordered sequence, not rowid equality; the generation digest includes rowid.
fn items_match(c: &Connection, cancel: &AtomicBool) -> R<bool> {
    let query = "SELECT list_id,uri,title,artist,album,added_date FROM";
    let mut old = sql(c.prepare(&format!("{query} main.playlist_items ORDER BY rowid")))?;
    let mut new = sql(c.prepare(&format!(
        "{query} temp.atlas_playlist_refresh_items ORDER BY rowid"
    )))?;
    let mut a = sql(old.query([]))?;
    let mut b = sql(new.query([]))?;
    let mut n = 0u64;
    loop {
        if n % 1024 == 0 {
            check(cancel)?;
        }
        match (sql(a.next())?, sql(b.next())?) {
            (None, None) => return Ok(true),
            (Some(x), Some(y)) => {
                for i in 0..6 {
                    if sql(x.get_ref(i))? != sql(y.get_ref(i))? {
                        return Ok(false);
                    }
                }
            }
            _ => return Ok(false),
        }
        n += 1;
    }
}

struct Plan {
    result: Value,
    digest: String,
    has_origin: bool,
    to_restore: i64,
}
fn plan(
    c: &Connection,
    path: &Path,
    progress: &mut dyn FnMut(u64, u64, &str),
    cancel: &AtomicBool,
) -> R<Plan> {
    check(cancel)?;
    progress(0, 0, "ZIPを確認しています…");
    check(cancel)?;
    let (a, digest) = archive::open_hashed(path, cancel)?;
    if a.kind != "account" {
        return Err("data.playlist.wrongType".into());
    }
    if !sql(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.sources WHERE kind='account')",
        [],
        |r| r.get::<_, bool>(0),
    ))? {
        return Err("data.playlist.notImported".into());
    }
    let origin = has_origin(c)?;
    if origin
        .as_ref()
        .is_some_and(|x| !valid_digest(x) || x != &digest)
    {
        return Err("data.playlist.zipMismatch".into());
    }
    let has_meta = table(c, "playlist_lists")?;
    let has_origin_table = table(c, "playlist_origin")?;
    let items = count(c, "SELECT count(*) FROM main.playlist_items")?;
    if items == 0 && origin.is_none() {
        return Err("data.playlist.noEvidence".into());
    }
    if items < 0 || items as u64 > MAX_ITEMS {
        return Err("data.playlist.limit".into());
    }
    sql(c.execute_batch(STAGE))?;
    if has_meta {
        sql(c.execute("INSERT INTO temp.atlas_playlist_refresh_existing SELECT list_id,name,uri FROM main.playlist_lists",[]))?;
    }
    let mut id = 0i64;
    let mut total_items = 0u64;
    let mut members = 0u64;
    let mut done = 0u64;
    let mut zip = a.zip;
    for (i, m) in a.entries.iter().enumerate() {
        check(cancel)?;
        progress(done, a.size, "ZIPを読み込み中");
        check(cancel)?;
        let mut entry = zip.by_index(i).map_err(|_| archive::invalid())?;
        let data = archive::read(&mut entry, m, &mut done, a.size, progress, cancel)?;
        if m.dir || !m.name.ends_with(".json") {
            continue;
        }
        let name = m.name.rsplit('/').next().ok_or_else(archive::invalid)?;
        let b = data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&data);
        if normalize::playlist_file(name) {
            members += 1;
            let cx = normalize::Input {
                db: c,
                kind: "account",
                name,
                cancel,
            };
            let n = normalize::consume_playlist_refresh(&cx, b, &mut id)?;
            total_items = total_items
                .checked_add(n)
                .filter(|x| *x <= MAX_ITEMS)
                .ok_or_else(|| "data.playlist.limit".to_string())?;
        } else {
            // All archive members are bounded/CRC checked. No other Account
            // data is imported or overwritten in this limited operation.
            normalize::validate_ignored_json(b, cancel)?;
        }
    }
    archive::verify_hash(zip.into_inner(), &digest, cancel)?;
    if members == 0 {
        return Err("data.playlist.noPlaylistFile".into());
    }
    progress(0, 0, "プレイリスト項目を照合しています…");
    check(cancel)?;
    if total_items != items as u64 || !items_match(c, cancel)? {
        return Err("data.playlist.itemsMismatch".into());
    }
    sql(c.execute_batch("CREATE INDEX temp.atlas_playlist_refresh_item_list ON atlas_playlist_refresh_items(list_id);"))?;
    // Every already known metadata row must agree exactly (including NULL,
    // empty strings, leading spaces and URI). Never replace an existing name.
    if sql(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM temp.atlas_playlist_refresh_existing e
          LEFT JOIN temp.atlas_playlist_refresh_lists n ON n.list_id=e.list_id
          WHERE n.list_id IS NULL OR NOT(e.name IS n.name AND e.uri IS n.uri))",
        [],
        |r| r.get::<_, bool>(0),
    ))? {
        return Err("data.playlist.metadataMismatch".into());
    }
    check(cancel)?;
    // Old schemas never kept empty-list identities. Even after a legacy
    // receipt is saved, do not promote previously unobserved candidates.
    sql(c.execute("INSERT INTO temp.atlas_playlist_refresh_restore
        SELECT n.list_id FROM temp.atlas_playlist_refresh_lists n
        WHERE EXISTS(SELECT 1 FROM temp.atlas_playlist_refresh_items i WHERE i.list_id=n.list_id)
        AND NOT EXISTS(SELECT 1 FROM temp.atlas_playlist_refresh_existing e WHERE e.list_id=n.list_id)",[]))?;
    let lists = count(c, "SELECT count(*) FROM temp.atlas_playlist_refresh_lists")?;
    let already = count(
        c,
        "SELECT count(*) FROM temp.atlas_playlist_refresh_existing",
    )?;
    let to_restore = count(
        c,
        "SELECT count(*) FROM temp.atlas_playlist_refresh_restore",
    )?;
    let empty=count(c,"SELECT count(*) FROM temp.atlas_playlist_refresh_lists n WHERE NOT EXISTS(SELECT 1 FROM temp.atlas_playlist_refresh_items i WHERE i.list_id=n.list_id)")?;
    let held=count(c,"SELECT count(*) FROM temp.atlas_playlist_refresh_lists n
        WHERE NOT EXISTS(SELECT 1 FROM temp.atlas_playlist_refresh_items i WHERE i.list_id=n.list_id)
        AND NOT EXISTS(SELECT 1 FROM temp.atlas_playlist_refresh_existing e WHERE e.list_id=n.list_id)")?;
    if lists != id || already + to_restore + held != lists {
        return Err(archive::invalid());
    }
    let (mut named, mut restorable_named) = (0i64, 0i64);
    {
        let mut st=sql(c.prepare("SELECT n.name,r.list_id IS NOT NULL FROM temp.atlas_playlist_refresh_lists n
            LEFT JOIN temp.atlas_playlist_refresh_restore r ON r.list_id=n.list_id ORDER BY n.list_id"))?;
        let mut rows = sql(st.query([]))?;
        while let Some(row) = sql(rows.next())? {
            check(cancel)?;
            let name: Option<String> = sql(row.get(0))?;
            let restore: bool = sql(row.get(1))?;
            if name.as_deref().is_some_and(|x| !x.trim().is_empty()) {
                named += 1;
                if restore {
                    restorable_named += 1;
                }
            }
        }
    }
    let known = known_account_receipt(c, &digest)?;
    let db_fingerprint = generation(c, has_meta, has_origin_table, cancel)?;
    let mut h = Sha256::new();
    h.update(b"atlas-playlist-metadata-plan-v1");
    hash_rows(c,&mut h,"SELECT rowid,list_id,uri,title,artist,album,added_date FROM temp.atlas_playlist_refresh_items ORDER BY rowid",cancel)?;
    hash_rows(
        c,
        &mut h,
        "SELECT list_id,name,uri FROM temp.atlas_playlist_refresh_lists ORDER BY list_id",
        cancel,
    )?;
    hash_rows(
        c,
        &mut h,
        "SELECT list_id FROM temp.atlas_playlist_refresh_restore ORDER BY list_id",
        cancel,
    )?;
    let result = json!({
        "lists":lists,"items":items,"namedLists":named,"missingNames":lists-named,
        "emptyLists":empty,"heldEmptyLists":held,"alreadyKnown":already,
        "toRestore":to_restore,"restorableNamedLists":restorable_named,
        "changed":to_restore>0,"noChange":to_restore==0,
        "match":if origin.is_some(){"known_playlist_zip"}else{"normalized_items"},
        "knownAccountReceipt":known,"accountVerified":false,
        "zipFingerprint":digest,"dbFingerprint":db_fingerprint,"normalizedFingerprint":hex(h)
    });
    check(cancel)?;
    Ok(Plan {
        result,
        digest,
        has_origin: origin.is_some(),
        to_restore,
    })
}
pub fn preview(
    c: &Connection,
    path: &Path,
    progress: &mut dyn FnMut(u64, u64, &str),
    cancel: &AtomicBool,
) -> R<Value> {
    // Works with read-only legacy connections and never initializes main
    // tables until a confirmed write. The temporary candidate is rolled back.
    let tx = sql(c.unchecked_transaction())?;
    let result = plan(&tx, path, progress, cancel).map(|p| p.result);
    tx.flush_prepared_statement_cache();
    sql(tx.rollback())?;
    result
}
pub fn commit(
    c: &mut Connection,
    path: &Path,
    expected: &Value,
    progress: &mut dyn FnMut(u64, u64, &str),
    cancel: &AtomicBool,
) -> R<Value> {
    check(cancel)?;
    let tx = sql(c.transaction_with_behavior(TransactionBehavior::Immediate))?;
    let result = (|| {
        let p = plan(&tx, path, progress, cancel)?;
        if &p.result != expected {
            return Err("data.playlist.previewChanged".into());
        }
        check(cancel)?;
        if p.to_restore > 0 {
            progress(0, 0, "プレイリスト名を保存しています…");
            check(cancel)?;
            init(&tx)?;
            let added=sql(tx.execute("INSERT INTO main.playlist_lists(list_id,name,uri)
                SELECT n.list_id,n.name,n.uri FROM temp.atlas_playlist_refresh_lists n
                JOIN temp.atlas_playlist_refresh_restore r ON r.list_id=n.list_id ORDER BY n.list_id",[]))?;
            if added as i64 != p.to_restore {
                return Err(archive::invalid());
            }
            if !p.has_origin {
                record_initial(&tx, &p.digest)?;
            }
        }
        check(cancel)?;
        Ok(p.result)
    })();
    tx.flush_prepared_statement_cache();
    match result {
        Ok(value) => {
            sql(tx.execute_batch(DROP_STAGE))?;
            progress(0, 0, "保存を確定しています…");
            check(cancel)?;
            sql(tx.commit())?;
            Ok(value)
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests;
