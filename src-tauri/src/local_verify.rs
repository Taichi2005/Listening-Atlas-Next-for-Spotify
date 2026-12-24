//! Explicitly opt-in, read-only validation of archives the operator supplies.
//! This test does not run in hosted CI and never prints paths, records or profile names.
use super::*;
use std::time::Instant;

#[test]
#[ignore = "operator-selected private ZIPs; run locally only"]
fn verify_selected_local_exports() {
    let files = std::env::var_os("ATLAS_LOCAL_VERIFY_ZIPS")
        .expect("Set ATLAS_LOCAL_VERIFY_ZIPS to the selected ZIP paths");
    let paths: Vec<PathBuf> = std::env::split_paths(&files).collect();
    assert!((1..=3).contains(&paths.len()));
    let mut c = rusqlite::Connection::open_in_memory().unwrap();
    c.execute_batch("PRAGMA temp_store=MEMORY; CREATE TABLE marks(key TEXT PRIMARY KEY);")
        .unwrap();
    ingest::init(&c).unwrap();
    let timer = Instant::now();
    let result =
        ingest::import(&mut c, &paths, &mut |_, _, _| {}, &AtomicBool::new(false)).unwrap();
    println!(
        "Archive import: {} ms. Source count: {}.",
        timer.elapsed().as_millis(),
        result["sources"].as_array().map_or(0, Vec::len)
    );
    for view in [
        "overview",
        "history",
        "rankings",
        "library",
        "playlists",
        "wrapped",
        "technical",
        "discovery",
    ] {
        let now = Instant::now();
        let data = analysis::query(&c, view, &serde_json::json!({"limit":10})).unwrap();
        assert!(data.is_object());
        assert!(data["rows"].as_array().is_some_and(|a| a.len() <= 10));
        println!("{}: OK in {} ms", view, now.elapsed().as_millis());
    }
    // Exact calendar bins, independent of table paging. Do not print dates,
    // titles, quantities or provider identifiers from the operator's exports.
    let now = Instant::now();
    let monthly = analysis::query(
        &c,
        "timeline",
        &serde_json::json!({"grain":"month","limit":1,"offset":40}),
    )
    .unwrap();
    let rail = monthly["rail"].as_array().unwrap();
    assert!(rail.len() <= 1200);
    if let Some(bin) = rail
        .iter()
        .rev()
        .find(|x| x["events"].as_u64().unwrap_or(0) > 0)
    {
        let daily = analysis::query(
            &c,
            "timeline",
            &serde_json::json!({
                "grain":"day","month":bin["key"],"rangeFrom":bin["from"],"rangeTo":bin["to"]
            }),
        )
        .unwrap();
        let rows = daily["rows"].as_array().unwrap();
        assert!(rows.len() <= 31);
        let events: u64 = rows.iter().map(|r| r["events"].as_u64().unwrap_or(0)).sum();
        let known: Vec<i64> = rows.iter().filter_map(|r| r["ms"].as_i64()).collect();
        let total = if known.is_empty() {
            None
        } else {
            Some(known.iter().sum::<i64>())
        };
        assert!(
            Some(events) == bin["events"].as_u64(),
            "日月記録件数の比較不一致"
        );
        assert!(total == bin["ms"].as_i64(), "日月集計の比較不一致");
    }
    println!(
        "JST timeline month/day totals: OK in {} ms",
        now.elapsed().as_millis()
    );
    for scope in ["listening", "technical"] {
        assert!(analysis::query(&c, "coverage", &serde_json::json!({"scope":scope})).is_ok());
    }
    for section in [
        "metrics", "series", "network", "routes", "devices", "quality",
    ] {
        let now = Instant::now();
        let result = analysis::query(
            &c,
            "technical",
            &serde_json::json!({"section":section,"grain":"month","limit":10}),
        )
        .unwrap();
        let charts = result["charts"].as_array().unwrap();
        for chart in charts {
            assert!(chart["unit"].as_str().is_some());
            for ser in chart["series"].as_array().unwrap() {
                for pt in ser["points"].as_array().unwrap() {
                    let eligible = pt["eligible"].as_u64().unwrap();
                    let observed = pt["observed"].as_u64().unwrap();
                    let missing = pt["missing"].as_u64().unwrap();
                    assert!(
                        observed.checked_add(missing) == Some(eligible),
                        "技術観測数と欠測の分母不一致"
                    );
                }
            }
        }
        println!(
            "Technical chart {}: OK in {} ms",
            section,
            now.elapsed().as_millis()
        );
    }
}

/// Only an operator-created isolated copy may be enriched here. Master
/// profile files and original ZIPs are never written by this test.
#[test]
#[ignore = "operator-selected isolated copy and local ZIPs"]
fn verify_isolated_upgrade() {
    use rusqlite::{types::ValueRef, Connection};
    use std::hash::{DefaultHasher, Hash, Hasher};
    let p = PathBuf::from(std::env::var_os("ATLAS_UPGRADE_VERIFY_DB").expect("Set isolated copy"));
    assert!(p.file_name().and_then(|s| s.to_str()) == Some("atlas-upgrade-verify.sqlite3"));
    assert!(
        p.parent()
            .and_then(|s| s.file_name())
            .and_then(|s| s.to_str())
            == Some("private-upgrade")
    );
    let p = p.canonicalize().unwrap();
    assert!(!std::env::var_os("LOCALAPPDATA")
        .and_then(|s| PathBuf::from(s).canonicalize().ok())
        .is_some_and(|s| p.starts_with(s)));
    let account =
        PathBuf::from(std::env::var_os("ATLAS_UPGRADE_ACCOUNT_ZIP").expect("Set source ZIP"));
    let tech = PathBuf::from(std::env::var_os("ATLAS_UPGRADE_TECH_ZIP").expect("Set source ZIP"));
    let mut c = storage::connect(&p, true).unwrap();
    fn fingerprint(c: &Connection, sql: &str) -> (u64, u64) {
        let mut s = c.prepare(sql).unwrap();
        let n = s.column_count();
        let mut rows = s.query([]).unwrap();
        let mut h = DefaultHasher::new();
        let mut count = 0u64;
        while let Some(r) = rows.next().unwrap() {
            for i in 0..n {
                match r.get_ref(i).unwrap() {
                    ValueRef::Null => 0u8.hash(&mut h),
                    ValueRef::Integer(v) => {
                        1u8.hash(&mut h);
                        v.hash(&mut h)
                    }
                    ValueRef::Real(v) => {
                        2u8.hash(&mut h);
                        v.to_bits().hash(&mut h)
                    }
                    ValueRef::Text(v) => {
                        3u8.hash(&mut h);
                        v.hash(&mut h)
                    }
                    ValueRef::Blob(v) => {
                        4u8.hash(&mut h);
                        v.hash(&mut h)
                    }
                }
            }
            count += 1;
        }
        (count, h.finish())
    }
    let exists = |c: &Connection, t: &str| {
        c.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?)",
            [t],
            |r| r.get::<_, bool>(0),
        )
        .unwrap()
    };
    let stable_queries=["sources","plays","saved","playlist_items","recommendations","marks","artwork","online_artwork_preference","wrapped_notes"].iter()
        .filter(|t|exists(&c,t)).map(|t|{let n=c.prepare(&format!("SELECT * FROM {t} LIMIT 0")).unwrap().column_count(); let order=(1..=n).map(|i|i.to_string()).collect::<Vec<_>>().join(",");format!("SELECT * FROM {t} ORDER BY {order}")}).chain(std::iter::once("SELECT * FROM tech WHERE metric NOT IN ('platform','wifi_bytes','carrier_bytes','ethernet_bytes','unknown_bytes','download_ms','cdn_resolve_ms') ORDER BY id".to_string())).collect::<Vec<_>>();
    let before = stable_queries
        .iter()
        .map(|q| fingerprint(&c, q))
        .collect::<Vec<_>>();
    let now = Instant::now();
    let cancel = AtomicBool::new(false);
    let a = ingest::refresh_wrapped(&mut c, &account, &cancel).expect("Wrapped refresh failed");
    assert!(a["years"].as_array().is_some_and(|a| !a.is_empty()));
    println!(
        "Wrapped-only upgrade of isolated copy: OK in {} ms",
        now.elapsed().as_millis()
    );
    let now = Instant::now();
    let r = ingest::refresh_technical(&mut c, &tech, &mut |_, _, _| {}, &cancel)
        .expect("Technical comparison or refresh failed");
    assert!(r["eventsBefore"] == r["eventsAfter"]);
    assert!(
        before
            == stable_queries
                .iter()
                .map(|q| fingerprint(&c, q))
                .collect::<Vec<_>>(),
        "Existing non-target rows changed"
    );
    println!(
        "Technical-only upgrade and identical existing normalized records: OK in {} ms",
        now.elapsed().as_millis()
    );
    assert!(c
        .query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))
        .is_ok_and(|s| s == "ok"));
    for view in [
        "year_review",
        "history",
        "rankings",
        "overview",
        "timeline",
        "technical",
    ] {
        let now = Instant::now();
        let result = analysis::query(&c, view, &serde_json::json!({"limit":10})).unwrap();
        assert!(result.is_object());
        if view == "history" {
            if let Some(row) = result["rows"].as_array().and_then(|a| a.first()) {
                let key = row["recordKey"].clone();
                assert!(key["opts"]["id"].is_i64());
                assert!(analysis::query(&c, "play_detail", &key["opts"]).is_ok());
            }
        }
        println!("{}: OK in {} ms", view, now.elapsed().as_millis());
    }
    // Optional user-supplied personal notes, never repository fixture values.
    // Only write to the isolated copy; conflicting existing notes abort the batch.
    if let Some(file) = std::env::var_os("ATLAS_UPGRADE_NOTES_FILE") {
        let file = PathBuf::from(file).canonicalize().unwrap();
        assert!(
            file.parent() == p.parent()
                && file.file_name().and_then(|s| s.to_str()) == Some("notes.json")
        );
        assert!(std::fs::metadata(&file).unwrap().len() <= 64 * 1024);
        let rows: Vec<Value> = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        assert!(rows.len() <= 100);
        let mut keys = std::collections::BTreeSet::new();
        let tx = c.transaction().unwrap();
        for r in &rows {
            let (year, cat, rank, label) = (
                r["year"].as_i64().unwrap(),
                r["category"].as_str().unwrap(),
                r["rank"].as_i64().unwrap(),
                r["label"].as_str().unwrap(),
            );
            let uri = r["uri"].as_str();
            let note = r["note"].as_str();
            assert!(
                keys.insert((year, cat, rank)),
                "Duplicate note in selected input"
            );
            let saved = ingest::wrapped_notes::read(&tx, year).unwrap();
            if let Some(old) = saved
                .iter()
                .find(|n| n["category"] == cat && n["rank"] == rank)
            {
                assert!(
                    old["label"] == label
                        && old["uri"].as_str() == uri
                        && old["note"].as_str() == note,
                    "Existing note conflicts; no overwrite"
                );
                continue;
            }
            ingest::wrapped_notes::put(&tx, year, cat, rank, label, uri, note).unwrap();
        }
        tx.commit().unwrap();
        for (year, cat, rank) in keys {
            let r = analysis::query(&c, "year_review", &serde_json::json!({"year":year})).unwrap();
            assert!(r["personal"]
                .as_array()
                .is_some_and(|v| v.iter().any(|n| n["category"] == cat && n["rank"] == rank)));
        }
        println!("Explicit local notes validated in isolated profile, without overwriting existing notes.");
    }
    println!("All existing non-target rows unchanged. No values or provider identifiers printed.");
}
