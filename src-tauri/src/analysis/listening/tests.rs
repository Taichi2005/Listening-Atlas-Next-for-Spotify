//! Anonymous, deterministic fixtures. These tests never open an on-disk profile.
use super::*;
use rusqlite::params;

fn fixture() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    c.execute_batch("CREATE TABLE plays(id INTEGER PRIMARY KEY,source TEXT,ts INTEGER,ms INTEGER,media TEXT,uri TEXT,title TEXT,artist TEXT,album TEXT,skipped INTEGER,shuffle INTEGER,offline INTEGER,platform TEXT,reason_start TEXT,reason_end TEXT);
        CREATE INDEX plays_source_ts ON plays(source,ts);
        CREATE VIEW history AS SELECT * FROM plays WHERE source=CASE WHEN EXISTS(SELECT 1 FROM plays WHERE source='extended') THEN 'extended' ELSE 'account' END;
        CREATE TABLE wrapped(year INTEGER,metric TEXT,rank INTEGER,uri TEXT,label TEXT,value REAL);
        CREATE TABLE saved(uri TEXT,kind TEXT,title TEXT,artist TEXT,album TEXT);
        CREATE TABLE playlist_items(list_id INTEGER,uri TEXT,title TEXT,artist TEXT,album TEXT,added_date TEXT);").unwrap();
    c
}
fn insert(
    c: &Connection,
    source: &str,
    ts: i64,
    ms: Option<i64>,
    uri: Option<&str>,
    title: Option<&str>,
) {
    c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist,album) VALUES (?1,?2,?3,'music',?4,?5,'Test artist','Test album')",params![source,ts,ms,uri,title]).unwrap();
}
fn read(c: &Connection, v: &str, o: Value) -> Value {
    super::query(c, v, &o).unwrap()
}
#[test]
fn jst_milliseconds_and_source_precedence() {
    let c = fixture();
    assert_eq!(midnight_jst("1970-01-01").unwrap(), -32400);
    assert_eq!(midnight_jst("1970-01-02").unwrap(), 54000);
    let jan = midnight_jst("2024-01-01").unwrap();
    insert(
        &c,
        "account",
        jan,
        Some(900_000),
        Some("test:shared"),
        Some("ordinary"),
    );
    assert_eq!(read(&c, "overview", json!({}))["rows"][0]["ms"], 900000);
    insert(
        &c,
        "extended",
        jan - 1,
        Some(1000),
        Some("test:shared"),
        Some("before"),
    );
    insert(
        &c,
        "extended",
        jan,
        Some(0),
        Some("test:zero"),
        Some("zero"),
    );
    insert(
        &c,
        "extended",
        jan,
        None,
        Some("test:unknown"),
        Some("unknown"),
    );
    let q = json!({"from":"2024-01-01","to":"2024-01-01"});
    let v = read(&c, "overview", q.clone());
    assert_eq!(
        v["rows"][0],
        json!({"month":"2024-01","events":2,"plays":0,"ms":0,"missing":1,"zero":1})
    );
    let h = read(&c, "history", q);
    assert_eq!(h["total"], 2);
    assert_eq!(h["rows"][0]["at"], "2024-01-01 00:00:00");
    assert_eq!(h["rows"][0]["ms"], Value::Null);
    assert_eq!(h["rows"][1]["ms"], 0);
    assert_eq!(
        read(&c, "overview", json!({"q":"unknown"}))["rows"][0]["ms"],
        Value::Null
    );
    assert_eq!(read(&c, "history", json!({}))["total"], 3);
}
#[test]
fn strict_date_and_enums() {
    let c = fixture();
    for invalid in [
        "2025-02-29",
        "2024-02-30",
        "1900-02-29",
        "2024-00-01",
        "2020-13-01",
        "2020-01-32",
        "0000-02-01",
        "2020-2-01",
        "2020-01-0é",
        "' OR 1=1 --",
    ] {
        assert!(midnight_jst(invalid).is_err(), "{invalid}");
    }
    assert!(midnight_jst("2000-02-29").is_ok());
    assert!(super::query(
        &c,
        "history",
        &json!({"from":"2024-02-02","to":"2024-02-01"})
    )
    .is_err());
    assert!(super::query(&c, "rankings", &json!({"metric":"sql"})).is_err());
    assert!(super::query(&c, "history", &json!({"offset":-1})).is_err());
    assert!(super::query(&c, "history", &json!({"q":1})).is_err());
    assert!(super::query(&c, "wrapped", &json!({"year":-1})).is_err());
}
#[test]
fn identity_metric_and_return_days() {
    let c = fixture();
    let start = midnight_jst("2024-01-01").unwrap();
    for day in [0, 0, 1] {
        insert(
            &c,
            "extended",
            start + day * 86400,
            Some(500),
            Some("test:a"),
            Some("Same"),
        );
    }
    insert(
        &c,
        "extended",
        start,
        Some(9000),
        Some("test:b"),
        Some("Same"),
    );
    insert(&c, "extended", start, Some(1), None, Some("Same"));
    insert(&c, "extended", start, Some(5), None, None);
    insert(&c, "extended", start, Some(0), Some("test:a"), Some("Same"));
    insert(&c, "extended", start, None, Some("test:a"), Some("Same"));
    let r = read(&c, "rankings", json!({"metric":"revisits"}));
    assert_eq!(r["total"], 3);
    assert_eq!(r["rows"][0]["uri"], "test:a");
    assert_eq!(r["rows"][0]["revisits"], 1);
    assert_eq!(r["rows"][0]["plays"], 3);
    let t = read(&c, "rankings", json!({"metric":"time","limit":1}));
    assert_eq!(t["rows"][0]["uri"], "test:b");
    assert_eq!(t["rows"][0]["ms"], 9000);
    let range = read(
        &c,
        "rankings",
        json!({"from":"2024-01-02","to":"2024-01-02"}),
    );
    assert_eq!(range["total"], 1);
    assert_eq!(range["rows"][0]["revisits"], 0);
    assert_eq!(
        read(&c, "rankings", json!({"group":"artist"}))["rows"][0]["plays"],
        6
    );
}
#[test]
fn rank_search_preserves_counts_after_rename() {
    let c = fixture();
    insert(
        &c,
        "extended",
        0,
        Some(18),
        Some("test:x"),
        Some("Older label"),
    );
    insert(
        &c,
        "extended",
        1,
        Some(72),
        Some("test:x"),
        Some("Newer label"),
    );
    insert(
        &c,
        "extended",
        2,
        Some(56),
        Some("test:y"),
        Some("Other label"),
    );
    let r = read(&c, "rankings", json!({"q":"older"}));
    assert_eq!(r["total"], 1);
    assert_eq!(r["rows"][0]["plays"], 2);
    assert_eq!(r["rows"][0]["ms"], 90);
}
#[test]
fn literal_search_page_limits_and_order() {
    let c = fixture();
    c.execute_batch("WITH RECURSIVE i(k) AS (SELECT 1 UNION ALL SELECT k+1 FROM i WHERE k<100000)
        INSERT INTO plays(source,ts,ms,media,title) SELECT 'account',1600000000+k/20,k,'music','Item' FROM i;").unwrap();
    insert(&c, "account", 0, Some(0), None, Some("100%_literal"));
    let first = read(&c, "history", json!({"limit":5000}));
    assert_eq!(first["rows"].as_array().unwrap().len(), 200);
    assert_eq!(first["total"], 100001);
    assert_eq!(first["rows"][0]["id"], 100000);
    let next = read(&c, "history", json!({"offset":200,"limit":1}));
    assert_eq!(next["rows"][0]["id"], 99800);
    assert_eq!(
        read(&c, "history", json!({"q":"%_","sort":"oldest"}))["total"],
        1
    );
    assert_eq!(read(&c, "history", json!({"q":"' OR 1=1 --"}))["total"], 0);
    assert_eq!(read(&c, "history", json!({"media":"podcast"}))["total"], 0);
    let r = read(&c, "rankings", json!({"limit":1}));
    assert_eq!(r["rows"][0]["plays"], 100000);
    assert!(read(&c, "history", json!({"offset":200000}))["rows"]
        .as_array()
        .unwrap()
        .is_empty());
}
#[test]
fn library_and_playlists_accurate_full_sizes() {
    let c = fixture();
    c.execute_batch("INSERT INTO saved VALUES('test:a','track','Amber','A','X'),('test:b','track','Amber','B',NULL);
        INSERT INTO playlist_items VALUES (1,'test:a','Amber','A','X','2024-01-01'),(1,'test:c','Blue',NULL,NULL,NULL),(2,'test:d','Day','D','X',NULL);").unwrap();
    assert_eq!(read(&c, "library", json!({"q":"amber"}))["total"], 2);
    let lists = read(&c, "playlists", json!({"q":"blue"}));
    assert_eq!(lists["total"], 1);
    assert_eq!(lists["rows"][0]["listId"], 1);
    assert_eq!(lists["rows"][0]["items"], 2);
    assert_eq!(lists["rows"][0]["dated"], 1);
    let items = read(&c, "playlists", json!({"listId":1}));
    assert_eq!(items["rows"][0]["addedDate"], "2024-01-01");
    assert_eq!(items["rows"][1]["title"], "Blue");
    assert!(items["rows"][1]["addedDate"].is_null());
}
#[test]
fn official_year_and_name_provenance() {
    let c = fixture();
    insert(&c, "account", 1000, Some(10), Some("test:a"), Some("Amber"));
    insert(
        &c,
        "account",
        1001,
        Some(10),
        Some("test:c"),
        Some("Old name"),
    );
    c.execute_batch("INSERT INTO saved VALUES('test:c','track','New name',NULL,NULL);
        INSERT INTO wrapped VALUES (2023,'top_track',1,'test:a',NULL,2),(2024,'top_track',1,'test:b',NULL,NULL),(2024,'top_track',2,'test:a',NULL,3),(2024,'top_track',3,'test:c',NULL,1),(2024,'top_genre',1,NULL,'Official genre',NULL),(2024,'total_ms',NULL,NULL,NULL,65000);").unwrap();
    let w = read(&c, "wrapped", json!({"year":2024}));
    assert_eq!(w["total"], 5);
    assert_eq!(w["years"], json!([2024, 2023]));
    let rows = w["rows"].as_array().unwrap();
    assert!(rows.iter().all(|row| row["year"] == 2024));
    let top = rows.iter().find(|r| r["uri"] == "test:b").unwrap();
    assert!(top["name"].is_null());
    assert!(top["valueText"].is_null());
    let local = rows.iter().find(|r| r["uri"] == "test:a").unwrap();
    assert_eq!(local["name"], "Amber");
    assert_eq!(local["nameSource"], "local");
    assert_eq!(local["valueText"], "3回");
    assert_eq!(
        rows.iter().find(|r| r["uri"] == "test:c").unwrap()["nameSource"],
        "ambiguous"
    );
    assert_eq!(
        rows.iter().find(|r| r["metric"] == "top_genre").unwrap()["nameSource"],
        "official"
    );
    assert_eq!(read(&c, "wrapped", json!({"q":"amber"}))["total"], 2);
    assert_eq!(
        read(&c, "wrapped", json!({"year":2024,"q":"総再生時間"}))["rows"][0]["valueText"],
        "1分5秒"
    );
    assert_eq!(read(&c, "wrapped", json!({"year":2022}))["total"], 0);
}
#[test]
fn empty_all_pages_keep_shape_and_unknown_duration() {
    let c = fixture();
    for view in [
        "overview",
        "history",
        "rankings",
        "library",
        "playlists",
        "wrapped",
    ] {
        let r = read(&c, view, json!({}));
        assert_eq!(r["total"], 0, "{view}");
        assert_eq!(r["rows"], json!([]));
        assert!(!r["columns"].as_array().unwrap().is_empty());
    }
    assert!(read(&c, "overview", json!({}))["summary"][0]["value"].is_null());
}

#[test]
fn legacy_wrapped_concept_is_identifier_not_a_name() {
    let c = rusqlite::Connection::open_in_memory().unwrap();
    crate::ingest::init(&c).unwrap();
    c.execute("INSERT INTO wrapped(year,metric,rank,uri,label,value) VALUES(2025,'top_genre',1,NULL,'spotify:concept:AAAAAAAAAAAAAAAAAAAAAA',NULL)",[]).unwrap();
    let r = super::query(&c, "wrapped", &serde_json::json!({"year":2025})).unwrap();
    assert!(r["rows"][0]["name"].is_null());
    assert_eq!(r["rows"][0]["nameSource"], "identifier");
}

#[test]
fn same_uri_metadata_uses_one_actual_history_row_and_year_detail_keys() {
    let c = rusqlite::Connection::open_in_memory().unwrap();
    crate::ingest::init(&c).unwrap();
    c.execute_batch("INSERT INTO plays(source,ts,ms,media,uri,title,artist,album) VALUES
        ('extended',1735690000,31000,'music','spotify:track:AAAAAAAAAAAAAAAAAAAAAA','A title','Z artist','A album'),
        ('extended',1735690010,33000,'music','spotify:track:AAAAAAAAAAAAAAAAAAAAAA','Z title','A artist','Z album'),
        ('extended',1735690010,31000,'music',NULL,'Synthetic no ID','Synthetic artist','Synthetic album');").unwrap();
    let r = crate::analysis::query(&c, "rankings", &serde_json::json!({"metric":"time"})).unwrap();
    let first = &r["rows"][0];
    assert_eq!(first["title"], "Z title");
    assert_eq!(first["artist"], "A artist");
    assert_eq!(first["album"], "Z album");
    assert_eq!(first["ms"], 64000);
    let o = crate::analysis::query(&c, "overview", &serde_json::json!({})).unwrap();
    let first = &o["topTrack"];
    assert_eq!(first["title"], "Z title");
    assert_eq!(first["artist"], "A artist");
    let w = crate::analysis::query(&c, "year_review", &serde_json::json!({"year":2025})).unwrap();
    assert_eq!(
        w["local"]["tracks"][0]["detailKey"]["opts"]["uri"],
        "spotify:track:AAAAAAAAAAAAAAAAAAAAAA"
    );
    assert_eq!(
        w["local"]["tracks"][1]["detailKey"]["opts"]["title"],
        "Synthetic no ID"
    );
    assert_eq!(
        w["local"]["artists"][0]["detailKey"]["view"],
        "artist_detail"
    );
    assert_eq!(w["local"]["albums"][0]["detailKey"]["view"], "album_detail");
}

#[test]
fn studio_rank_by_30_seconds_keeps_other_group_totals() {
    let c=fixture();
    insert(&c,"extended",0,Some(30_000),Some("test:a"),Some("Earlier"));
    insert(&c,"extended",1,Some(1_001),Some("test:a"),Some("Later"));
    insert(&c,"extended",2,Some(29_999),Some("test:b"),Some("Earlier"));
    insert(&c,"extended",3,Some(31_000),Some("test:c"),Some("Another"));
    insert(&c,"extended",4,Some(31_000),Some("test:c"),Some("Another"));
    let v=read(&c,"rankings",json!({"metric":"plays30"}));
    assert_eq!(v["total"],2);
    assert_eq!(v["rows"][0]["uri"],"test:c");
    assert_eq!(v["rows"][0]["plays30"],2);
    let v=read(&c,"rankings",json!({"metric":"plays30","q":"Earlier"}));
    assert_eq!(v["total"],1);
    assert_eq!(v["rows"][0]["uri"],"test:a");
    assert_eq!(v["rows"][0]["plays30"],1);
    assert_eq!(v["rows"][0]["plays"],2);
    assert_eq!(v["rows"][0]["ms"],31_001);
}

#[test]
fn exact_time_range_is_half_open_and_keeps_whole_record_duration() {
    let c = fixture();
    let day = midnight_jst("2024-02-29").unwrap();
    let uri = "spotify:track:AAAAAAAAAAAAAAAAAAAAAA";
    for (offset, duration) in [(43199, Some(200)), (43200, Some(7200000)), (46799, None), (46800, Some(300))] {
        insert(&c, "extended", day + offset, duration, Some(uri), Some("Synthetic track"));
    }
    insert(&c, "account", day + 43200, Some(99_000), Some(uri), Some("Ordinary duplicate"));
    let o = json!({"uri":uri,"media":"music","from":"2024-02-29","to":"2024-02-29",
        "fromAt":"2024-02-29 12:00:00","toAtExclusive":"2024-02-29 13:00:00","sort":"oldest"});
    let result = read(&c, "track_detail", o.clone());
    assert_eq!(result["stats"]["events"], 2);
    assert_eq!(result["stats"]["plays"], 1);
    assert_eq!(result["stats"]["ms"], 7_200_000);
    assert_eq!(result["stats"]["missing"], 1);
    assert_eq!(result["lifetimeStats"]["events"], 4);
    assert_eq!(result["total"], 2);
    assert_eq!(result["selection"]["fromAt"], o["fromAt"]);
    assert_eq!(result["selection"]["toAtExclusive"], o["toAtExclusive"]);
    let mut empty = o;
    empty["to"] = json!("2024-02-28");
    empty["from"] = json!("2024-02-28");
    assert_eq!(read(&c, "history", empty)["total"], 0);
}

#[test]
fn explicit_jst_time_bounds_reject_partial_invalid_or_inverted_values() {
    assert_eq!(timestamp_jst("2024-02-29 23:59:59").unwrap(), midnight_jst("2024-03-01").unwrap() - 1);
    assert_eq!(timestamp_jst("2025-01-01 00:00:00").unwrap(), midnight_jst("2025-01-01").unwrap());
    for o in [
        json!({"fromAt":"2024-02-29 00:00:00"}),
        json!({"fromAt":"","toAtExclusive":""}),
        json!({"fromAt":"2023-02-29 00:00:00","toAtExclusive":"2023-03-01 00:00:00"}),
        json!({"fromAt":"2024-02-29 24:00:00","toAtExclusive":"2024-03-01 00:00:00"}),
        json!({"fromAt":"2024-02-29 12:60:00","toAtExclusive":"2024-02-29 13:00:00"}),
        json!({"fromAt":"2024-02-29 12:00:60","toAtExclusive":"2024-02-29 13:00:00"}),
        json!({"fromAt":"2024-02-29T12:00:00Z","toAtExclusive":"2024-02-29 13:00:00"}),
        json!({"fromAt":"2024-02-29 13:00:00","toAtExclusive":"2024-02-29 12:00:00"}),
        json!({"fromAt":0,"toAtExclusive":1}),
    ] {
        assert_eq!(explicit_time_bounds(&o).unwrap_err(), "data.error.jstTimeRange");
    }
    assert_eq!(explicit_time_bounds(&json!({})).unwrap(), None);
}

#[test]
fn day_drill_fixed_search_preserves_selected_stats_separate_from_detail_search() {
    let c = fixture();
    let day = midnight_jst("2024-02-29").unwrap();
    let uri = "spotify:track:AAAAAAAAAAAAAAAAAAAAAA";
    insert(&c, "extended", day + 1, Some(1000), Some(uri), Some("Synthetic matching title"));
    insert(&c, "extended", day + 2, Some(3000), Some(uri), Some("Synthetic renamed title"));
    let o=json!({"uri":uri,"from":"2024-02-29","to":"2024-02-29","scopeQ":"matching","q":"no match"});
    let result=read(&c,"track_detail",o);
    assert_eq!(result["stats"]["events"],1);
    assert_eq!(result["stats"]["ms"],1000);
    assert_eq!(result["lifetimeStats"]["events"],2);
    assert_eq!(result["lifetimeStats"]["ms"],4000);
    assert_eq!(result["total"],0);
    assert_eq!(result["selection"]["scopeQ"],"matching");
}
