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
