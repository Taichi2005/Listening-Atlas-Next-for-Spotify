//! Offline, transactional import. No archive member is extracted to disk.
//!
//! Each profile owns a connection to its own database. An import appends one
//! or more previously absent source types in a single transaction. A rejected
//! member, duplicate source, failed write, or cancellation discards the batch.
//! Extended playback is the primary source when it has at least one row.
//! Account and technical records never inflate that history. The ordinary
//! source remains in plays for explicit coverage checks.
//!
//! Timestamp columns are UTC Unix seconds; local dates are a presentation concern.
//! NULL means unavailable, not zero. Spotify entities require a type and a
//! 22-character base62 id. Technical event_id identifies one input event
//! (not a Spotify user/device/session); metric=event is its denominator row.
//! Tech categories are fixed allowlists, never raw device, network, or service
//! strings. The import stores no ZIP paths, unfiltered JSON, or extracted files.
mod archive;
pub(crate) mod history_update;
pub(crate) mod playlist_refresh;
mod normalize;
pub(crate) mod wrapped_notes;
mod wrapped_refresh;
pub(crate) use wrapped_refresh::refresh_wrapped;
mod technical_refresh;
pub(crate) use technical_refresh::refresh_technical;
#[cfg(test)]
mod tests;
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};
type R<T> = Result<T, String>;
fn sql<T>(r: rusqlite::Result<T>) -> R<T> {
    r.map_err(|_| "データベースに記録できませんでした。".into())
}
fn check(c: &AtomicBool) -> R<()> {
    if c.load(Ordering::Acquire) {
        Err("取り込みをキャンセルしました。".into())
    } else {
        Ok(())
    }
}
pub fn init(c: &Connection) -> R<()> {
    wrapped_notes::init(c)?;
    sql(c.execute_batch("
 CREATE TABLE IF NOT EXISTS sources(kind TEXT PRIMARY KEY CHECK(kind IN('account','technical','extended')));
 CREATE TABLE IF NOT EXISTS plays(id INTEGER PRIMARY KEY,source TEXT NOT NULL,ts INTEGER NOT NULL,ms INTEGER,media TEXT NOT NULL,uri TEXT,title TEXT,artist TEXT,album TEXT,skipped INTEGER,shuffle INTEGER,offline INTEGER,platform TEXT,reason_start TEXT,reason_end TEXT);
 CREATE INDEX IF NOT EXISTS plays_source_time ON plays(source,ts);
 CREATE INDEX IF NOT EXISTS plays_uri_time ON plays(uri,ts);
 CREATE VIEW IF NOT EXISTS history AS SELECT * FROM plays WHERE source=CASE WHEN EXISTS(SELECT 1 FROM plays WHERE source='extended') THEN 'extended' ELSE 'account' END;
 CREATE TABLE IF NOT EXISTS saved(uri TEXT,kind TEXT NOT NULL,title TEXT,artist TEXT,album TEXT);
 CREATE INDEX IF NOT EXISTS saved_uri ON saved(uri);
 CREATE TABLE IF NOT EXISTS playlist_items(list_id INTEGER NOT NULL,uri TEXT,title TEXT,artist TEXT,album TEXT,added_date TEXT);
 CREATE INDEX IF NOT EXISTS playlist_uri ON playlist_items(uri);
 CREATE TABLE IF NOT EXISTS wrapped(year INTEGER NOT NULL,metric TEXT NOT NULL,rank INTEGER,uri TEXT,label TEXT,value REAL);
 CREATE TABLE IF NOT EXISTS wrapped_concepts(year INTEGER NOT NULL,uri TEXT NOT NULL,term TEXT NOT NULL,PRIMARY KEY(year,uri,term));
 CREATE TABLE IF NOT EXISTS recommendations(id INTEGER PRIMARY KEY,ts INTEGER NOT NULL,channel TEXT NOT NULL,uri TEXT NOT NULL);
 CREATE INDEX IF NOT EXISTS rec_time ON recommendations(ts,uri);
 CREATE TABLE IF NOT EXISTS tech(id INTEGER PRIMARY KEY, event_id INTEGER NOT NULL,ts INTEGER NOT NULL,kind TEXT NOT NULL,uri TEXT,metric TEXT NOT NULL,value REAL,category TEXT);
 CREATE INDEX IF NOT EXISTS tech_kind_time ON tech(kind,ts);
 "))?;
    history_update::init(c)?;
    playlist_refresh::init(c)?;
    Ok(())
}
pub fn import(
    c: &mut Connection,
    paths: &[PathBuf],
    progress: &mut dyn FnMut(u64, u64, &str),
    cancel: &AtomicBool,
) -> R<Value> {
    check(cancel)?;
    if !(1..=3).contains(&paths.len()) {
        return Err("一度に選べるのは異なる種類のZIPを1～3個です。".into());
    }
    let tx = sql(c.transaction())?;
    init(&tx)?;
    let mut archives = Vec::new();
    let mut kinds = HashSet::new();
    let mut total = 0;
    for path in paths {
        check(cancel)?;
        let (a, digest) = archive::open_hashed(path, cancel)?;
        if !kinds.insert(a.kind)
            || sql(tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM sources WHERE kind=?1)",
                [a.kind],
                |r| r.get::<_, bool>(0),
            ))?
        {
            return Err(
                "同じ種類のZIPは重ねて取り込めません。今回の変更は保存していません。".into(),
            );
        }
        total += a.size;
        if total > archive::MAX_TOTAL {
            return Err("展開サイズの合計が上限を超えています。".into());
        }
        archives.push((a,digest))
    }
    let mut done = 0;
    let mut rows = 0u64;
    let mut playlist_next = 0i64;
    for (a,digest) in archives {
        let kind = a.kind;
        let mut history_members=0usize;
        let mut playlist_members=0usize;
        let mut ignored_members=0i64;
        let mut zip = a.zip;
        for (i, m) in a.entries.iter().enumerate() {
            check(cancel)?;
            progress(done, total, "ZIPを確認中");
            let mut entry = zip.by_index(i).map_err(|_| archive::invalid())?;
            let data = archive::read(&mut entry, m, &mut done, total, progress, cancel)?;
            if m.dir || !m.name.ends_with(".json") {
                continue;
            }
            let name = m.name.rsplit('/').next().unwrap();
            if normalize::history_file(name){history_members+=1;}else{ignored_members+=1;}
            if kind=="account" && normalize::playlist_file(name){playlist_members+=1;}
            let bytes = data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&data);
            let context = normalize::Input {
                db: &tx,
                kind,
                name,
                cancel,
            };
            normalize::consume(&context, bytes, &mut rows, &mut playlist_next)?;
        }
        archive::verify_hash(zip.into_inner(),&digest,cancel)?;
        sql(tx.execute("INSERT INTO sources(kind) VALUES(?)", params![kind]))?;
        if kind=="account" && playlist_members>0 {
            playlist_refresh::record_initial(&tx,&digest)?;
        }
        if matches!(kind,"account"|"extended") && history_members>0 {
            history_update::record_initial(&tx,kind,&digest,ignored_members)?;
        }
    }
    let count = |q: &str| sql(tx.query_row(q, [], |r| r.get::<_, i64>(0)));
    let mut source_list = Vec::new();
    for k in ["extended", "account", "technical"] {
        if sql(tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM sources WHERE kind=?)",
            [k],
            |r| r.get::<_, bool>(0),
        ))? {
            source_list.push(k)
        }
    }
    let primary = sql(
        tx.query_row("SELECT (SELECT source FROM history LIMIT 1)", [], |r| {
            r.get::<_, Option<String>>(0)
        }),
    )?;
    let result = json!({"sources":source_list,"primarySource":primary,"historyRows":count("SELECT COUNT(*) FROM history")?,
  "recommendationSlots":count("SELECT COUNT(*) FROM recommendations")?,"technicalObservations":count("SELECT COUNT(*) FROM tech WHERE metric='event'")?,
  "savedItems":count("SELECT COUNT(*) FROM saved")?,"playlistItems":count("SELECT COUNT(*) FROM playlist_items")?,"wrappedRows":count("SELECT COUNT(*) FROM wrapped")?});
    progress(done, total, "保存を確定中");
    check(cancel)?;
    sql(tx.commit())?;
    Ok(result)
}
