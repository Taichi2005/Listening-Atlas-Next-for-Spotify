//! Explicit append-only updates of one already imported history source.
//! Preview never writes main tables; confirm recomputes the verified ZIP and
//! the selected profile's history generation under a write transaction.
//! Archive/row normalization is shared with initial import. The account and
//! extended sources are intentionally never deduplicated across one another.
use super::{archive, check, normalize, sql, R};
use rusqlite::{params, types::ValueRef, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{path::Path, sync::atomic::AtomicBool};

const MAX_PROFILE_ROWS: i64 = 5_000_000;
const MAX_RECEIPTS: i64 = 4096;
const STAGE: &str = "CREATE TEMP TABLE atlas_history_update_stage(
 id INTEGER PRIMARY KEY,source TEXT NOT NULL,ts INTEGER NOT NULL,ms INTEGER,media TEXT NOT NULL,
 uri TEXT,title TEXT,artist TEXT,album TEXT,skipped INTEGER,shuffle INTEGER,offline INTEGER,
 platform TEXT,reason_start TEXT,reason_end TEXT,exact_second INTEGER NOT NULL DEFAULT 0);";
const DROP_STAGE: &str = "DROP TABLE IF EXISTS temp.atlas_history_update_link;
 DROP TABLE IF EXISTS temp.atlas_history_update_decision;
 DROP TABLE IF EXISTS temp.atlas_history_update_old;
 DROP TABLE IF EXISTS temp.atlas_history_update_stage;";

pub(crate) fn init(c: &Connection) -> R<()> {
    sql(c.execute_batch(
        "CREATE TABLE IF NOT EXISTS main.history_update_receipts(
        digest TEXT PRIMARY KEY,source TEXT NOT NULL CHECK(source IN('extended','account')),
        incoming INTEGER NOT NULL,handled INTEGER NOT NULL,ambiguous INTEGER NOT NULL,
        rejected INTEGER NOT NULL,first_utc INTEGER,last_utc INTEGER,ignored_members INTEGER NOT NULL);
        CREATE TABLE IF NOT EXISTS main.history_update_precision(
        play_id INTEGER PRIMARY KEY,exact_second INTEGER NOT NULL CHECK(exact_second IN(0,1)));",
    ))
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Coverage {
    rows: i64,
    first_utc: Option<i64>,
    last_utc: Option<i64>,
}
impl Coverage {
    fn union(self, other: Self) -> Self {
        Self {
            rows: self.rows + other.rows,
            first_utc: match (self.first_utc, other.first_utc) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            },
            last_utc: match (self.last_utc, other.last_utc) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (a, b) => a.or(b),
            },
        }
    }
}
fn coverage_query(c: &Connection, q: &str, args: impl rusqlite::Params) -> R<Coverage> {
    sql(c.query_row(q, args, |r| {
        Ok(Coverage {
            rows: r.get(0)?,
            first_utc: r.get(1)?,
            last_utc: r.get(2)?,
        })
    }))
}
fn coverage(c: &Connection, source: &str) -> R<Coverage> {
    coverage_query(
        c,
        "SELECT count(*),min(ts),max(ts) FROM main.plays WHERE source=?1",
        [source],
    )
}
fn has_table(c: &Connection, name: &str) -> R<bool> {
    sql(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.sqlite_master WHERE type='table' AND name=?1)",
        [name],
        |r| r.get(0),
    ))
}
fn valid_hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|x| x.is_ascii_digit() || (b'a'..=b'f').contains(&x))
}
#[derive(Clone, Copy)]
struct Receipt {
    incoming: Coverage,
    handled: i64,
    ambiguous: i64,
    rejected: i64,
    ignored_members: i64,
}
fn receipt(c: &Connection, source: &str, digest: &str) -> R<Option<Receipt>> {
    if !has_table(c, "history_update_receipts")? {
        return Ok(None);
    }
    sql(c
        .query_row(
            "SELECT incoming,handled,ambiguous,rejected,first_utc,last_utc,ignored_members
         FROM main.history_update_receipts WHERE digest=?1 AND source=?2",
            params![digest, source],
            |r| {
                Ok(Receipt {
                    incoming: Coverage {
                        rows: r.get(0)?,
                        first_utc: r.get(4)?,
                        last_utc: r.get(5)?,
                    },
                    handled: r.get(1)?,
                    ambiguous: r.get(2)?,
                    rejected: r.get(3)?,
                    ignored_members: r.get(6)?,
                })
            },
        )
        .optional())
}
fn store_receipt(c: &Connection, source: &str, digest: &str, r: Receipt) -> R<()> {
    if !valid_hash(digest) || !matches!(source, "account" | "extended") {
        return Err(archive::invalid());
    }
    let count: i64 = sql(c.query_row(
        "SELECT count(*) FROM main.history_update_receipts",
        [],
        |r| r.get(0),
    ))?;
    if count >= MAX_RECEIPTS {
        return Err("data.import.historyReceiptLimit".into());
    }
    sql(c.execute("INSERT INTO main.history_update_receipts(digest,source,incoming,handled,ambiguous,rejected,first_utc,last_utc,ignored_members)
        VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![digest,source,r.incoming.rows,r.handled,r.ambiguous,r.rejected,r.incoming.first_utc,r.incoming.last_utc,r.ignored_members]))?;
    Ok(())
}
/// Initial import records only a digest and aggregate receipt, not the path or
/// raw archive. Older databases without the receipt remain readable.
pub(super) fn record_initial(
    c: &Connection,
    source: &str,
    digest: &str,
    ignored_members: i64,
) -> R<()> {
    let cov = coverage(c, source)?;
    store_receipt(
        c,
        source,
        digest,
        Receipt {
            incoming: cov,
            handled: cov.rows,
            ambiguous: 0,
            rejected: 0,
            ignored_members,
        },
    )
}

// Unambiguous typed framing avoids concatenation collisions. The digest covers
// the canonical stored history (not a user identifier or a raw source file);
// neither digest is sent to JS, only an opaque one-shot token from the router.
fn hash_query(c: &Connection, h: &mut Sha256, q: &str, cancel: &AtomicBool) -> R<()> {
    h.update(q.as_bytes());
    let mut stmt = sql(c.prepare(q))?;
    let n = stmt.column_count();
    let mut rows = sql(stmt.query([]))?;
    let mut count = 0u64;
    while let Some(r) = sql(rows.next())? {
        if count % 1024 == 0 {
            check(cancel)?;
        }
        count += 1;
        h.update([0xFE]);
        for i in 0..n {
            match sql(r.get_ref(i))? {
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
    h.update(count.to_le_bytes());
    Ok(())
}
fn generation(c: &Connection, cancel: &AtomicBool) -> R<String> {
    let mut h = Sha256::new();
    h.update(b"listening-atlas-history-update-v1");
    hash_query(
        c,
        &mut h,
        "SELECT kind FROM main.sources ORDER BY kind",
        cancel,
    )?;
    hash_query(c,&mut h,"SELECT id,source,ts,ms,media,uri,title,artist,album,skipped,shuffle,offline,platform,reason_start,reason_end FROM main.plays ORDER BY id",cancel)?;
    if has_table(c, "history_update_precision")? {
        hash_query(
            c,
            &mut h,
            "SELECT play_id,exact_second FROM main.history_update_precision ORDER BY play_id",
            cancel,
        )?;
    }
    if has_table(c, "history_update_receipts")? {
        hash_query(c,&mut h,"SELECT digest,source,incoming,handled,ambiguous,rejected,first_utc,last_utc,ignored_members FROM main.history_update_receipts ORDER BY digest",cancel)?;
    }
    check(cancel)?;
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn outside(c: &Connection, ext: Coverage, include_added: bool) -> R<i64> {
    let (Some(first), Some(last)) = (ext.first_utc, ext.last_utc) else {
        return Ok(0);
    };
    let old: i64 = sql(c.query_row(
        "SELECT count(*) FROM main.plays WHERE source='account' AND (ts<?1 OR ts>?2)",
        params![first, last],
        |r| r.get(0),
    ))?;
    let added: i64 = if include_added {
        sql(c.query_row("SELECT count(*) FROM temp.atlas_history_update_stage s
          JOIN temp.atlas_history_update_decision d ON d.id=s.id WHERE d.decision='add' AND s.source='account' AND (s.ts<?1 OR s.ts>?2)",params![first,last],|r|r.get(0)))?
    } else {
        0
    };
    Ok(old + added)
}

fn retained_outside_incoming(
    c: &Connection,
    source: &str,
    old: Coverage,
    incoming: Coverage,
) -> R<Value> {
    let empty = Coverage::default();
    match (incoming.first_utc, incoming.last_utc) {
        (Some(first), Some(last)) => Ok(json!({
            "before": coverage_query(c,"SELECT count(*),min(ts),max(ts) FROM main.plays WHERE source=?1 AND ts<?2",params![source,first])?,
            "after": coverage_query(c,"SELECT count(*),min(ts),max(ts) FROM main.plays WHERE source=?1 AND ts>?2",params![source,last])?,
            "noIncoming":empty,
        })),
        _=>Ok(json!({"before":empty,"after":empty,"noIncoming":old})),
    }
}

fn legacy_precision_rows(c: &Connection, source: &str, old: Coverage) -> R<i64> {
    if has_table(c,"history_update_precision")? {
        sql(c.query_row("SELECT count(*) FROM main.plays p LEFT JOIN main.history_update_precision q ON q.play_id=p.id WHERE p.source=?1 AND q.play_id IS NULL",[source],|r|r.get(0)))
    } else { Ok(old.rows) }
}

/// Match only strict stored identities and preserve their multiplicity. The
/// prior schema lost fractional precision; legacy Extended rows are compared
/// at their stored UTC second, not claimed as raw byte-identical events.
/// Legacy Account rows lack reliable seconds and stay ambiguous in overlap.
fn decide(c: &Connection, source: &str, old: Coverage, cancel: &AtomicBool) -> R<()> {
    let precise = has_table(c, "history_update_precision")?;
    let old_sql = if precise {
        "INSERT INTO temp.atlas_history_update_old(ts,ms,media,uri,exact_second)
         SELECT p.ts,p.ms,p.media,p.uri,coalesce(q.exact_second,CASE WHEN p.source='extended' THEN 1 ELSE 0 END)
         FROM main.plays p LEFT JOIN main.history_update_precision q ON q.play_id=p.id WHERE p.source=?1"
    } else {
        "INSERT INTO temp.atlas_history_update_old(ts,ms,media,uri,exact_second)
         SELECT ts,ms,media,uri,CASE WHEN source='extended' THEN 1 ELSE 0 END FROM main.plays WHERE source=?1"
    };
    sql(c.execute_batch("CREATE TEMP TABLE atlas_history_update_old(ts INTEGER NOT NULL,ms INTEGER,media TEXT NOT NULL,uri TEXT,exact_second INTEGER NOT NULL);
        CREATE TEMP TABLE atlas_history_update_decision(id INTEGER PRIMARY KEY,decision TEXT NOT NULL);"))?;
    sql(c.execute(old_sql, [source]))?;
    sql(c.execute_batch("CREATE INDEX temp.atlas_hu_old_time ON atlas_history_update_old(ts);
        CREATE INDEX temp.atlas_hu_old_key ON atlas_history_update_old(ts,uri,media,ms,exact_second);"))?;
    check(cancel)?;
    // A minute-precision record can overlap a precise second in that minute.
    // Conflicting duration, uncertain URI, or media for the same URI/second
    // is not proof of another event. In Account's observed range, unmatched
    // rows are conservatively held rather than silently synthesizing identity.
    sql(c.execute(
        "WITH ranked AS (
            SELECT id,ts,media,uri,ms,exact_second,row_number() OVER(PARTITION BY ts,media,uri,ms,exact_second ORDER BY id) AS occurrence
            FROM temp.atlas_history_update_stage s
        ), known AS (
            SELECT ts,media,uri,ms,count(*) AS n FROM temp.atlas_history_update_old
            WHERE exact_second=1 AND uri IS NOT NULL AND ms IS NOT NULL
            GROUP BY ts,media,uri,ms
        )
        INSERT INTO temp.atlas_history_update_decision(id,decision)
        SELECT s.id,CASE
          WHEN s.exact_second=1 AND s.uri IS NOT NULL AND s.ms IS NOT NULL AND s.occurrence<=coalesce(k.n,0) THEN 'duplicate'
          WHEN EXISTS(SELECT 1 FROM temp.atlas_history_update_old o
              WHERE o.exact_second=0 AND o.ts BETWEEN s.ts-(s.ts%60) AND s.ts-(s.ts%60)+59) THEN 'ambiguous'
          WHEN EXISTS(SELECT 1 FROM temp.atlas_history_update_old o WHERE o.ts=s.ts AND
              (o.uri IS NULL OR s.uri IS NULL OR (o.uri=s.uri AND
                (o.ms IS NULL OR s.ms IS NULL OR o.ms<>s.ms OR o.media<>s.media)))) THEN 'ambiguous'
          WHEN ?1='account' AND s.ts-(s.ts%60) BETWEEN ?2-(?2%60) AND ?3-(?3%60)
              AND NOT(s.exact_second=1 AND s.uri IS NOT NULL AND s.ms IS NOT NULL AND coalesce(k.n,0)>0) THEN 'ambiguous'
          WHEN (s.exact_second<>1 OR s.uri IS NULL OR s.ms IS NULL) AND s.ts BETWEEN ?2 AND ?3 THEN 'ambiguous'
          ELSE 'add' END
        FROM ranked s LEFT JOIN known k ON k.ts=s.ts AND k.media=s.media AND k.uri=s.uri AND k.ms=s.ms",
        params![source,old.first_utc,old.last_utc],
    ))?;
    check(cancel)
}

struct Plan {
    result: Value,
    source: &'static str,
    digest: String,
    receipt: Receipt,
    exact_zip: bool,
    added: i64,
}
fn make_plan(c: &Connection, path: &Path, progress: &mut dyn FnMut(u64,u64,&str), cancel: &AtomicBool) -> R<Plan> {
    check(cancel)?;
    progress(0,0,"ZIPを確認しています…");
    check(cancel)?;
    let (a, digest) = archive::open_hashed(path, cancel)?;
    let source = a.kind;
    if !matches!(source, "account" | "extended") {
        return Err("data.import.historyWrongType".into());
    }
    if !sql(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.sources WHERE kind=?1)",
        [source],
        |r| r.get::<_, bool>(0),
    ))? {
        return Err("data.import.historyNotImported".into());
    }
    progress(0,0,"現在の履歴を確認しています…");
    check(cancel)?;
    let old = coverage(c, source)?;
    let old_account = coverage(c, "account")?;
    let old_ext = coverage(c, "extended")?;
    let old_primary = if old_ext.rows > 0 {
        Some("extended")
    } else if old_account.rows > 0 {
        Some("account")
    } else {
        None
    };
    let generation = generation(c, cancel)?;
    let exact = receipt(c, source, &digest)?;
    if exact.is_none() && has_table(c, "history_update_receipts")? {
        let n: i64 = sql(c.query_row(
            "SELECT count(*) FROM main.history_update_receipts",
            [],
            |r| r.get(0),
        ))?;
        if n >= MAX_RECEIPTS {
            return Err("data.import.historyReceiptLimit".into());
        }
    }
    let mut ignored_members = 0i64;
    let mut history_members = 0i64;
    for m in &a.entries {
        if m.dir || !m.name.ends_with(".json") {
            continue;
        }
        let name = m.name.rsplit('/').next().ok_or_else(archive::invalid)?;
        if normalize::history_file(name) {
            history_members += 1
        } else {
            ignored_members += 1
        }
    }
    if history_members == 0 {
        return Err("data.import.historyNoHistory".into());
    }
    let mut added = Coverage::default();
    let legacy = legacy_precision_rows(c,source,old)?;
    let mut normalized_fingerprint = Sha256::new();
    let (r, duplicates, exact_zip) = if let Some(previous) = exact {
        // The identical, previously validated bytes were already processed.
        // Preserve earlier unresolved counts instead of calling them duplicates.
        if previous.handled < 0 || previous.ambiguous < 0 || previous.rejected < 0
            || previous.ignored_members != ignored_members
            || previous.handled > old.rows
            || previous.handled.checked_add(previous.ambiguous).and_then(|n|n.checked_add(previous.rejected)) != Some(previous.incoming.rows)
            || (previous.incoming.rows==0 && (previous.incoming.first_utc.is_some()||previous.incoming.last_utc.is_some()))
            || (previous.incoming.rows>0 && !matches!((previous.incoming.first_utc,previous.incoming.last_utc),(Some(a),Some(b)) if a<=b))
        {
            return Err("data.import.historyReceiptMismatch".into());
        }
        archive::verify_hash(a.zip.into_inner(), &digest, cancel)?;
        normalized_fingerprint.update(b"known-verified-zip");
        (previous, previous.handled, true)
    } else {
        sql(c.execute_batch(STAGE))?;
        let mut zip = a.zip;
        let mut done = 0u64;
        let mut rows = 0u64;
        for (i, m) in a.entries.iter().enumerate() {
            check(cancel)?;
            progress(done,a.size,"ZIPを読み込み中");
            check(cancel)?;
            let mut entry = zip.by_index(i).map_err(|_| archive::invalid())?;
            let bytes = archive::read(&mut entry, m, &mut done, a.size, progress, cancel)?;
            if m.dir || !m.name.ends_with(".json") {
                continue;
            }
            let name = m.name.rsplit('/').next().ok_or_else(archive::invalid)?;
            let b = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
            if normalize::history_file(name) {
                let cx = normalize::Input {
                    db: c,
                    kind: source,
                    name,
                    cancel,
                };
                normalize::consume_history_update(&cx, b, &mut rows)?;
            } else {
                // Account metadata is deliberately not refreshed. Validate
                // syntax and bounded structure but do not normalize/store it.
                normalize::validate_ignored_json(b, cancel)?;
            }
        }
        progress(done,a.size,"ZIPを読み込み中");
        check(cancel)?;
        archive::verify_hash(zip.into_inner(), &digest, cancel)?;
        progress(0,0,"再生履歴の差分を照合しています…");
        check(cancel)?;
        let incoming = coverage_query(
            c,
            "SELECT count(*),min(ts),max(ts) FROM temp.atlas_history_update_stage",
            [],
        )?;
        decide(c, source, old, cancel)?;
        added = coverage_query(
            c,
            "SELECT count(*),min(s.ts),max(s.ts) FROM temp.atlas_history_update_stage s
            JOIN temp.atlas_history_update_decision d ON d.id=s.id WHERE d.decision='add'",
            [],
        )?;
        let duplicates: i64 = sql(c.query_row(
            "SELECT count(*) FROM temp.atlas_history_update_decision WHERE decision='duplicate'",
            [],
            |r| r.get(0),
        ))?;
        let ambiguous: i64 = sql(c.query_row(
            "SELECT count(*) FROM temp.atlas_history_update_decision WHERE decision='ambiguous'",
            [],
            |r| r.get(0),
        ))?;
        if incoming.rows != rows as i64
            || incoming.rows != duplicates + ambiguous + added.rows
            || duplicates > old.rows
        {
            return Err(archive::invalid());
        }
        // Bind every sanitized row and its decision, not just summary counts,
        // to the preview. This also guards changed normalization results.
        hash_query(c,&mut normalized_fingerprint,"SELECT s.id,s.source,s.ts,s.ms,s.media,s.uri,s.title,s.artist,s.album,s.skipped,s.shuffle,s.offline,s.platform,s.reason_start,s.reason_end,s.exact_second,d.decision FROM temp.atlas_history_update_stage s JOIN temp.atlas_history_update_decision d ON d.id=s.id ORDER BY s.id",cancel)?;
        (
            Receipt {
                incoming,
                handled: duplicates + added.rows,
                ambiguous,
                rejected: 0,
                ignored_members,
            },
            duplicates,
            false,
        )
    };
    let next = old.union(added);
    if old_account.rows + old_ext.rows + added.rows > MAX_PROFILE_ROWS {
        return Err("data.import.historyRowLimit".into());
    }
    let next_ext = if source == "extended" { next } else { old_ext };
    let next_account = if source == "account" {
        next
    } else {
        old_account
    };
    let next_primary = if next_ext.rows > 0 {
        Some("extended")
    } else if next_account.rows > 0 {
        Some("account")
    } else {
        None
    };
    let outside_old = outside(c, old_ext, false)?;
    let outside_next = outside(c, next_ext, !exact_zip && source == "account")?;
    let retained=retained_outside_incoming(c,source,old,r.incoming)?;
    let result = json!({
        "source":source,
        "counts":{"incoming":r.incoming.rows,"existing":old.rows,"added":added.rows,"duplicates":duplicates,
            "ambiguous":r.ambiguous,"rejected":r.rejected,"oldOnly":old.rows-duplicates,"removed":0},
        "oldCoverage":old,"incomingCoverage":r.incoming,"resultCoverage":next,
        "addedCoverage":added,"retainedOutsideIncoming":retained,"oldPrimarySource":old_primary,"primarySource":next_primary,
        "oldPrimaryRows":if old_ext.rows>0{old_ext.rows}else{old_account.rows},
        "resultPrimaryRows":if next_ext.rows>0{next_ext.rows}else{next_account.rows},
        "outsidePrimary":{"oldRows":outside_old,"resultRows":outside_next},
        "accountRowsKeptSeparate":if next_ext.rows>0 {next_account.rows}else{0},
        "exactZip":exact_zip,"noChange":added.rows==0,
        "legacyPrecisionRows":legacy,"historyMembers":history_members,"ignoredMembers":r.ignored_members,
        "preserved":{"oldHistory":true,"otherSources":true,"wrapped":true,"marks":true,"notes":true,"artwork":true,"consent":true,"saved":true,"playlists":true},
        "accountVerified":false,
        "dbFingerprint":generation,"zipFingerprint":digest,
        "normalizedFingerprint":normalized_fingerprint.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>(),
    });
    check(cancel)?;
    Ok(Plan {
        result,
        source,
        digest,
        receipt: r,
        exact_zip,
        added: added.rows,
    })
}

#[cfg(test)]
pub fn preview(c: &Connection, zip: &Path, cancel: &AtomicBool) -> R<Value> {
    preview_progress(c,zip,&mut |_,_,_|{},cancel)
}
pub fn preview_progress(c: &Connection, zip: &Path, progress:&mut dyn FnMut(u64,u64,&str), cancel: &AtomicBool) -> R<Value> {
    // This connection can be read-only; all staging objects live in temp and
    // the transaction is always rolled back, even on error/cancellation.
    let tx = sql(c.unchecked_transaction())?;
    let planned = make_plan(&tx, zip, progress, cancel).map(|p| p.result);
    tx.flush_prepared_statement_cache();
    sql(tx.rollback())?;
    planned
}

#[cfg(test)]
pub fn commit(c: &mut Connection, zip: &Path, expected: &Value, cancel: &AtomicBool) -> R<Value> {
    commit_progress(c,zip,expected,&mut |_,_,_|{},cancel)
}
pub fn commit_progress(c: &mut Connection, zip: &Path, expected: &Value, progress:&mut dyn FnMut(u64,u64,&str), cancel: &AtomicBool) -> R<Value> {
    check(cancel)?;
    let tx = sql(c.transaction_with_behavior(TransactionBehavior::Immediate))?;
    let result = (|| {
        let plan = make_plan(&tx, zip, progress, cancel)?;
        if &plan.result != expected {
            return Err("data.import.historyPreviewChanged".into());
        }
        check(cancel)?;
        if !plan.exact_zip {
            progress(0,0,"履歴の差分を保存しています…");
            check(cancel)?;
            init(&tx)?;
            if plan.added > 0 {
                let base: i64 = sql(tx.query_row(
                    "SELECT max(coalesce((SELECT max(id) FROM main.plays),0),0)",
                    [],
                    |r| r.get(0),
                ))?;
                if base.checked_add(plan.added).is_none() {
                    return Err(archive::invalid());
                }
                sql(tx.execute_batch("CREATE TEMP TABLE atlas_history_update_link(id INTEGER PRIMARY KEY,play_id INTEGER NOT NULL UNIQUE);"))?;
                sql(tx.execute("INSERT INTO temp.atlas_history_update_link
                    SELECT id,?1+row_number() OVER(ORDER BY id) FROM temp.atlas_history_update_decision WHERE decision='add'",[base]))?;
                let inserted=sql(tx.execute("INSERT INTO main.plays(id,source,ts,ms,media,uri,title,artist,album,skipped,shuffle,offline,platform,reason_start,reason_end)
                    SELECT l.play_id,s.source,s.ts,s.ms,s.media,s.uri,s.title,s.artist,s.album,s.skipped,s.shuffle,s.offline,s.platform,s.reason_start,s.reason_end
                    FROM temp.atlas_history_update_link l JOIN temp.atlas_history_update_stage s ON s.id=l.id ORDER BY l.play_id",[]))?;
                if inserted as i64 != plan.added {
                    return Err(archive::invalid());
                }
                check(cancel)?;
                sql(tx.execute("INSERT INTO main.history_update_precision(play_id,exact_second)
                    SELECT l.play_id,s.exact_second FROM temp.atlas_history_update_link l JOIN temp.atlas_history_update_stage s ON s.id=l.id",[]))?;
            }
            store_receipt(&tx, plan.source, &plan.digest, plan.receipt)?;
        }
        check(cancel)?;
        Ok(plan.result)
    })();
    tx.flush_prepared_statement_cache();
    match result {
        Ok(result) => {
            sql(tx.execute_batch(DROP_STAGE))?;
            progress(0,0,"保存を確定しています…");
            check(cancel)?;
            sql(tx.commit())?;
            Ok(result)
        }
        Err(e) => Err(e), // Drop rolls back all main and temp writes.
    }
}

#[cfg(test)]
mod tests;
