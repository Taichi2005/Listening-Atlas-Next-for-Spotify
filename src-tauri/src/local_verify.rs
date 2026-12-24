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
}
