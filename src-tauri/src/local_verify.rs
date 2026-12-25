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

/// Explicitly supplied, read-only online-backup COPY and previously imported
/// ZIPs. This never writes or prints any record, identifier, path, or total;
/// hosted CI skips it. The original profile is not a legal input.
#[test]
#[ignore = "operator-created private snapshot and selected original ZIPs; local only"]
fn verify_060_isolated_history() {
    use serde_json::json;
    use std::collections::HashSet;
    let path = PathBuf::from(std::env::var_os("ATLAS_HISTORY_VERIFY_DB").expect("Isolated snapshot required"));
    assert!(
        path.file_name().and_then(|s|s.to_str())==Some("atlas-history-update-verify.sqlite3") &&
        path.parent().and_then(|p|p.file_name()).and_then(|s|s.to_str()).is_some_and(|s|s.starts_with("private-history-verify-")),
        "Only a dedicated isolated backup is accepted"
    );
    let files = std::env::var_os("ATLAS_HISTORY_VERIFY_ZIPS").expect("Same previously imported archives required");
    let paths:Vec<_> = std::env::split_paths(&files).collect();
    assert!(paths.len()==2,"Select the original Account and Extended history ZIPs");
    let c=storage::connect(&path,false).expect("Cannot open isolated snapshot");
    assert!(c.query_row("PRAGMA quick_check",[],|r|r.get::<_,String>(0)).is_ok_and(|v|v=="ok"));
    assert!(c.query_row("SELECT count(*) FROM sources",[],|r|r.get::<_,i64>(0)).is_ok_and(|n|n==3));
    let baseline_cases=[
        ("overview",json!({})),("history",json!({"limit":10})),("rankings",json!({"metric":"time","limit":10})),
        ("timeline",json!({"grain":"month","limit":10})),("library",json!({"limit":10})),("playlists",json!({"limit":10})),
        ("wrapped",json!({})),("year_review",json!({"year":2025})),("year_review",json!({"year":2026})),
        ("technical",json!({"section":"quality","limit":10})),("technical",json!({"section":"network","limit":10})),
        ("discovery",json!({"section":"new","limit":10})),("discovery",json!({"section":"rediscovery","limit":10})),
    ];
    let snapshot=|c:&rusqlite::Connection|baseline_cases.iter().map(|(view,opts)|
        analysis::query(c,view,opts).expect("Existing query failed")).collect::<Vec<_>>();
    let before=snapshot(&c);
    let (n,ms,plays):(i64,Option<i64>,i64)=c.query_row(
        "SELECT count(*),sum(CASE WHEN ms>=0 THEN ms END),count(CASE WHEN ms>0 THEN 1 END) FROM history",[],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
    let habits=analysis::query(&c,"habits",&json!({"limit":10})).expect("Habits query failed");
    assert!(habits["stats"]["events"].as_i64()==Some(n) && habits["stats"]["ms"].as_i64()==ms &&
        habits["stats"]["plays"].as_i64()==Some(plays),"Habit totals disagree with canonical SQL");
    let cells=habits["heatmap"].as_array().expect("Heatmap missing");
    assert!(cells.len()==168 && cells.iter().filter_map(|p|p["events"].as_i64()).sum::<i64>()==n,
        "Weekday/hour bin totals disagree");
    let studio=analysis::query(&c,"habits",&json!({"summaryOnly":true})).expect("Studio totals failed");
    assert!(studio["stats"]==habits["stats"],"Studio differs from Habits");
    let ranking=analysis::query(&c,"rankings",&json!({"group":"track","metric":"plays30","limit":10})).expect("Studio ranking failed");
    assert!(ranking["rows"].as_array().is_some_and(|a|a.iter().all(|r|r["plays30"].as_i64().is_some_and(|n|n>0))));
    let cmp=analysis::query(&c,"time_machine",&json!({"preset":"last_year_week","limit":10})).expect("Time machine failed");
    assert!(cmp["rows"].as_array().is_some_and(|a|a.len()<=10));
    for section in ["discoveries","recommendations","returns"]{
        let r=analysis::query(&c,"retention",&json!({"section":section,"limit":10})).expect("Retention failed");
        assert!(r["rows"].as_array().is_some_and(|a|a.len()<=10));
    }
    let opts=json!({"count":50,"familiarPct":40,"newPct":30,"rediscoveryPct":30,"artistCap":3,"recentDays":7,"seed":"operator-isolated-check"});
    let mix=analysis::query(&c,"mix",&opts).expect("Mix generation failed");
    assert!(mix==analysis::query(&c,"mix",&opts).expect("Mix regeneration failed"),"Mix was not deterministic");
    let rows=mix["rows"].as_array().expect("Mix rows missing");
    let mut identifiers=HashSet::new();
    assert!(rows.len()<=50 && rows.iter().all(|r|r["uri"].as_str().is_some_and(|u|
        u.strip_prefix("spotify:track:").is_some_and(|k|k.len()==22 && k.bytes().all(|b|b.is_ascii_alphanumeric()))&&identifiers.insert(u))),
        "Mix identifiers or quotas invalid");
    for zip in paths{
        let result=ingest::history_update::preview(&c,&zip,&AtomicBool::new(false)).expect("Same-archive preview failed");
        assert!(result["counts"]["added"].as_i64()==Some(0) && result["counts"]["removed"].as_i64()==Some(0),
            "Identical original archive would change canonical history");
        assert!(result["noChange"]==true,"Same-archive preview did not report unchanged history");
    }
    assert!(snapshot(&c)==before,"Read-only preview changed an existing analysis");
    assert!(c.query_row("SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN('history_update_receipts','history_update_precision')",[],|r|r.get::<_,i64>(0)).is_ok_and(|n|n==0),
        "Read-only preview migrated the isolated legacy profile");
    println!("Isolated 3-source legacy profile: habit/Studio aggregate equality, Time Machine, retention, deterministic unique Mix, same-original-history ZIP no changes, existing analyses unchanged.");
}

/// Read-only spot checks against an operator-created isolated profile COPY.
/// No dates, counts, names, identifiers or paths are printed. Skipped in CI.
#[test]
#[ignore = "operator-created isolated day-detail profile copy; local only"]
fn verify_061_isolated_day_detail() {
    use rusqlite::{Connection, OpenFlags, params};
    use serde_json::json;
    let path = PathBuf::from(std::env::var_os("ATLAS_DAY_VERIFY_DB").expect("Isolated copy required"));
    assert!(
        path.file_name().and_then(|s|s.to_str())==Some("atlas-day-detail-verify.sqlite3") &&
        path.parent().and_then(|p|p.file_name()).and_then(|s|s.to_str()).is_some_and(|s|s.starts_with("private-day-verify-")),
        "Only a dedicated isolated backup is accepted"
    );
    let c=Connection::open_with_flags(path,OpenFlags::SQLITE_OPEN_READ_ONLY|OpenFlags::SQLITE_OPEN_NO_MUTEX).expect("Cannot read isolated copy");
    c.pragma_update(None,"query_only",true).expect("Read-only guard failed");
    assert!(c.query_row("PRAGMA quick_check",[],|r|r.get::<_,String>(0)).is_ok_and(|v|v=="ok"),"Isolated copy integrity");
    let mut days=Vec::<String>::new();
    for sql in [
        "SELECT date(min(ts),'unixepoch','+9 hours') FROM history",
        "SELECT date(max(ts),'unixepoch','+9 hours') FROM history",
        "SELECT date(ts,'unixepoch','+9 hours') d FROM history GROUP BY d ORDER BY count(*) DESC,d LIMIT 1",
    ] {
        if let Ok(d)=c.query_row(sql,[],|r|r.get::<_,String>(0)){if !days.contains(&d){days.push(d);}}
    }
    assert!(!days.is_empty(),"Isolated copy has no observed days");
    const COUNT:&str="count(*),count(CASE WHEN ms>0 THEN 1 END),count(CASE WHEN ms>=30000 THEN 1 END),count(CASE WHEN ms=0 THEN 1 END),count(CASE WHEN ms IS NULL OR ms<0 THEN 1 END),sum(CASE WHEN ms>=0 THEN ms END)";
    fn independent(c:&Connection, d:&str, media:&str, hour:Option<i64>, minute:Option<i64>)->(i64,i64,i64,i64,i64,Option<i64>) {
        let sql=format!("SELECT {COUNT} FROM history WHERE date(ts,'unixepoch','+9 hours')=?1 AND (?2='all' OR media=?2) AND (?3 IS NULL OR cast(strftime('%H',ts,'unixepoch','+9 hours') AS INTEGER)=?3) AND (?4 IS NULL OR cast(strftime('%M',ts,'unixepoch','+9 hours') AS INTEGER)=?4)");
        c.query_row(&sql,params![d,media,hour,minute],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).expect("Independent local aggregate failed")
    }
    fn agree(v:&serde_json::Value,n:(i64,i64,i64,i64,i64,Option<i64>)) {
        assert!(v["events"].as_i64()==Some(n.0)&&v["plays"].as_i64()==Some(n.1)&&v["plays30"].as_i64()==Some(n.2)&&v["zero"].as_i64()==Some(n.3)&&v["missing"].as_i64()==Some(n.4)&&v["ms"].as_i64()==n.5,"Day/time aggregate differs from independent SQLite");
    }
    fn select_max(bins:&[serde_json::Value])->usize {
        bins.iter().enumerate().max_by_key(|(_,b)|b["events"].as_i64().unwrap_or(0)).map(|(i,_)|i).unwrap_or(0)
    }
    for d in days {
        for media in ["all","music"] {
            let o=json!({"day":d,"from":d,"to":d,"media":media,"limit":40,"trackLimit":40});
            let day=analysis::query(&c,"day_detail",&o).expect("Day detail failed");
            let expected=independent(&c,&d,media,None,None);
            agree(&day["dayStats"],expected);
            agree(&day["stats"],expected);
            assert!(day["total"].as_i64()==Some(expected.0),"Day history total differs");
            assert!(day["rows"].as_array().is_some_and(|r|r.len()<=40),"Day page not bounded");
            let timeline=analysis::query(&c,"timeline",&json!({"from":d,"to":d,"grain":"day","media":media})).expect("Old daily graph failed");
            if let Some(bin)=timeline["rows"].as_array().and_then(|r|r.first()) {
                for key in ["events","plays","zero","missing","ms"]{
                    assert!(bin[key]==day["dayStats"][key],"Old daily graph differs from day detail");
                }
            }
            let hours=day["hours"].as_array().expect("Hour bins missing");
            assert!(hours.len()==24,"Hour bins count");
            for(i,h)in hours.iter().enumerate(){agree(h,independent(&c,&d,media,Some(i as i64),None));}
            let hour=select_max(hours) as i64;
            let mut hour_opts=o.clone();hour_opts["hour"]=json!(hour);
            let hr=analysis::query(&c,"day_detail",&hour_opts).expect("Hour detail failed");
            agree(&hr["stats"],independent(&c,&d,media,Some(hour),None));
            assert!(hr["hours"]==day["hours"],"Fixed hour rail moved");
            let mins=hr["minutes"].as_array().expect("Minute bins missing");
            assert!(mins.len()==60,"Minute bins count");
            for(i,m)in mins.iter().enumerate(){agree(m,independent(&c,&d,media,Some(hour),Some(i as i64)));}
            let minute=select_max(mins) as i64;
            let mut min_opts=hour_opts;min_opts["minute"]=json!(minute);
            let mn=analysis::query(&c,"day_detail",&min_opts).expect("Minute detail failed");
            agree(&mn["stats"],independent(&c,&d,media,Some(hour),Some(minute)));
            assert!(mn["hours"]==day["hours"]&&mn["minutes"]==hr["minutes"],"Minute selection changed fixed rails");
            if let Some(t)=hr["tracks"].as_array().and_then(|r|r.iter().find(|r|r["detailKey"]["view"]=="track_detail")){
                let scoped=analysis::query(&c,"track_detail",&t["detailKey"]["opts"]).expect("Scoped track detail failed");
                assert!(scoped["stats"]["events"]==t["events"]&&scoped["stats"]["ms"]==t["ms"],"Scoped track detail disagrees with hour ranking");
                assert!(scoped["selection"]["fromAt"]==hr["selection"]["fromAt"]&&scoped["selection"]["toAtExclusive"]==hr["selection"]["toAtExclusive"],"Scoped track lost exact time");
            }
            if let Some(r)=mn["rows"].as_array().and_then(|r|r.first()){
                let event=analysis::query(&c,"play_detail",&r["recordKey"]["opts"]).expect("Single-play query failed");
                assert!(event["event"]["id"]==r["id"]&&event["event"]["ts"]==r["ts"]&&event["event"]["ms"]==r["ms"],"Individual play differs");
            }
        }
    }
    assert!(c.query_row("PRAGMA quick_check",[],|r|r.get::<_,String>(0)).is_ok_and(|v|v=="ok"),"Isolated copy integrity after read");
    println!("Isolated day/hour/minute: independent totals, previous daily timeline, fixed rails, media scope, exact track/play detail, bounded pages and read-only integrity all agree.");
}


/// Repair only an operator-created isolated profile COPY after preview. This is
/// not an application command, never touches a live DB and is ignored in CI.
/// All preexisting table schemas/rows and representative analytics must agree;
/// no names, identifiers or selected file paths are printed.
#[test]
#[ignore = "local isolated playlist metadata repair copy only"]
fn verify_062_isolated_playlist_names() {
    use rusqlite::{Connection,types::ValueRef};
    use serde_json::{json, Value};
    use sha2::{Digest,Sha256};
    use std::collections::BTreeMap;
    let path=PathBuf::from(std::env::var_os("ATLAS_PLAYLIST_VERIFY_DB").expect("Dedicated isolated copy required"));
    assert!(path.file_name().and_then(|v|v.to_str())==Some("atlas-playlist-verify.sqlite3") &&
        path.parent().and_then(|v|v.file_name()).and_then(|v|v.to_str()).is_some_and(|v|v.starts_with("private-playlist-verify-")),
        "Only a dedicated isolated backup is accepted");
    let zip=PathBuf::from(std::env::var_os("ATLAS_PLAYLIST_VERIFY_ZIP").expect("Original selected Account ZIP required"));
    fn snapshot(c:&Connection)->BTreeMap<String,Vec<u8>>{
        let mut st=c.prepare("SELECT name,sql FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name NOT IN('playlist_lists','playlist_origin') ORDER BY name").expect("Table manifest");
        let tables=st.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?))).expect("Table manifest")
            .collect::<Result<Vec<_>,_>>().expect("Table manifest");
        let mut out=BTreeMap::new();
        for (table,definition) in tables{
            let mut h=Sha256::new();h.update(definition.as_bytes());
            let quote=|v:&str|format!("\"{}\"",v.replace('"',"\"\""));
            let sql=if definition.to_ascii_uppercase().contains("WITHOUT ROWID"){
                let mut k=c.prepare("SELECT name FROM pragma_table_info(?1) WHERE pk>0 ORDER BY pk").expect("Existing primary key");
                let keys=k.query_map([&table],|r|r.get::<_,String>(0)).expect("Existing primary key")
                    .collect::<Result<Vec<_>,_>>().expect("Existing primary key");
                assert!(!keys.is_empty(),"Primary-key table missing key");
                format!("SELECT * FROM {} ORDER BY {}",quote(&table),keys.iter().map(|v|quote(v)).collect::<Vec<_>>().join(","))
            }else{format!("SELECT rowid,* FROM {} ORDER BY rowid",quote(&table))};
            let mut q=c.prepare(&sql).expect("Existing table readable");
            let width=q.column_count();let mut rows=q.query([]).expect("Existing table readable");
            while let Some(row)=rows.next().expect("Existing row readable"){
                h.update([0xff]);
                for i in 0..width{
                    match row.get_ref(i).expect("Existing field readable"){
                        ValueRef::Null=>h.update([0]),
                        ValueRef::Integer(n)=>{h.update([1]);h.update(n.to_le_bytes())},
                        ValueRef::Real(n)=>{h.update([2]);h.update(n.to_bits().to_le_bytes())},
                        ValueRef::Text(v)=>{h.update([3]);h.update((v.len() as u64).to_le_bytes());h.update(v)},
                        ValueRef::Blob(v)=>{h.update([4]);h.update((v.len() as u64).to_le_bytes());h.update(v)}
                    }
                }
            }
            out.insert(table,h.finalize().to_vec());
        }
        out
    }
    let cases=[("overview",json!({})),("history",json!({"limit":20})),("rankings",json!({"limit":20})),
        ("library",json!({"limit":20})),("wrapped",json!({})),("year_review",json!({})),
        ("technical",json!({"section":"quality","limit":20})),("discovery",json!({"section":"new","limit":20}))];
    let results=|c:&Connection| cases.iter().map(|(v,o)|analysis::query(c,v,o).expect("Existing query")).collect::<Vec<Value>>();
    let flag=AtomicBool::new(false);let mut progress=|_:u64,_:u64,_:&str|{};
    let c=storage::connect(&path,false).expect("Open isolated copy");
    assert!(c.query_row("PRAGMA quick_check",[],|r|r.get::<_,String>(0)).is_ok_and(|x|x=="ok"));
    assert!(c.query_row("SELECT count(*) FROM main.sources",[],|r|r.get::<_,i64>(0)).is_ok_and(|x|x==3),"Expected existing three-source profile");
    let before=snapshot(&c);let before_analyses=results(&c);
    let item_groups=c.query_row("SELECT count(DISTINCT list_id) FROM playlist_items",[],|r|r.get::<_,i64>(0)).expect("Old list groups");
    let items=c.query_row("SELECT count(*) FROM playlist_items",[],|r|r.get::<_,i64>(0)).expect("Old item count");
    let before_query=analysis::query(&c,"playlists",&json!({"limit":200})).expect("Old playlist query");
    let expected=ingest::playlist_refresh::preview(&c,&zip,&mut progress,&flag).expect("Exact source preview");
    assert!(expected["items"].as_i64()==Some(items)&&expected["toRestore"].as_i64()==Some(item_groups)&&expected["restorableNamedLists"].as_i64()==Some(item_groups),"Restoration did not identify existing names");
    assert!(snapshot(&c)==before && results(&c)==before_analyses,"Preview changed an original value");
    assert!(analysis::query(&c,"playlists",&json!({"limit":200})).is_ok_and(|x|x==before_query),"Preview modified playlist output");
    drop(c);
    let mut c=storage::connect(&path,true).expect("Open isolated copy for metadata-only verification");
    c.pragma_update(None,"temp_store","MEMORY").expect("Temporary staging");
    let applied=ingest::playlist_refresh::commit(&mut c,&zip,&expected,&mut progress,&flag).expect("Exact source commit");
    assert!(applied==expected,"Confirmed result changed");
    assert!(snapshot(&c)==before && results(&c)==before_analyses,"A non-target table or analysis changed");
    assert!(c.query_row("PRAGMA quick_check",[],|r|r.get::<_,String>(0)).is_ok_and(|x|x=="ok"));
    assert!(c.query_row("SELECT count(*) FROM playlist_lists",[],|r|r.get::<_,i64>(0)).is_ok_and(|n|n==item_groups),"Recovered list count");
    let after=analysis::query(&c,"playlists",&json!({"limit":200})).expect("Restored playlist query");
    assert!(after["total"].as_i64()==Some(item_groups)&&after["missingNameCount"].as_i64()==Some(0)&&after["restoreAvailable"]==false,"Restored names not visible");
    let rows=after["rows"].as_array().expect("Restored rows");
    for r in rows{
        assert!(r["name"].as_str().is_some_and(|s|!s.trim().is_empty())&&r.get("titleKey").is_none(),"Original name did not survive localization");
        let id=r["listId"].as_i64().expect("Local list identity");
        let detail=analysis::query(&c,"playlists",&json!({"listId":id,"limit":40})).expect("Restored list detail");
        assert!(detail["playlist"]["name"]==r["name"],"Restored list detail name differs");
    }
    let again=ingest::playlist_refresh::preview(&c,&zip,&mut progress,&flag).expect("Repeat original preview");
    assert!(again["noChange"]==true && again["toRestore"].as_i64()==Some(0),"Repeated source would change data");
    println!("Isolated original Account ZIP: exact matched playlist items; names restored; every preexisting table and representative analytics unchanged; repeat is a no-op. No private values printed.");
}
