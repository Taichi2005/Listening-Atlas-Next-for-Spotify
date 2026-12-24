//! Anonymous synthetic calendar fixtures only; never opens a stored profile.
use super::*;
use rusqlite::params;

fn db() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    c.execute_batch("CREATE TABLE plays(id INTEGER PRIMARY KEY, source TEXT, ts INTEGER, ms INTEGER, media TEXT, uri TEXT, title TEXT, artist TEXT, album TEXT);
       CREATE INDEX src_ts ON plays(source,ts);
       CREATE VIEW history AS SELECT * FROM plays WHERE source=CASE WHEN EXISTS(SELECT 1 FROM plays WHERE source='extended') THEN 'extended' ELSE 'account' END;").unwrap();
    c
}
fn add(
    c: &Connection,
    source: &str,
    day: &str,
    seconds: i64,
    ms: Option<i64>,
    media: &str,
    title: &str,
) {
    c.execute(
        "INSERT INTO plays(source,ts,ms,media,title) VALUES(?1,?2,?3,?4,?5)",
        params![
            source,
            midnight_jst(day).unwrap() + seconds,
            ms,
            media,
            title
        ],
    )
    .unwrap();
}
fn read(c: &Connection, o: Value) -> Value {
    super::query(c, &o).unwrap()
}
fn row<'a>(r: &'a Value, series: &str, key: &str) -> &'a Value {
    r[series]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["key"] == key)
        .unwrap()
}
fn sum_ms(rows: &Value) -> i64 {
    rows.as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r["ms"].as_i64())
        .sum()
}
fn sum_events(rows: &Value) -> i64 {
    rows.as_array()
        .unwrap()
        .iter()
        .map(|r| r["events"].as_i64().unwrap())
        .sum()
}
#[test]
fn full_rail_independent_of_page_and_selection() {
    let c = db();
    for (day, ms) in [("2020-01-15", 10), ("2023-06-01", 20), ("2025-12-31", 30)] {
        add(&c, "extended", day, 0, Some(ms), "music", "Synthetic");
    }
    let r = read(&c, json!({"grain":"month","limit":1,"offset":10}));
    assert_eq!(r["rail"].as_array().unwrap().len(), 72);
    assert_eq!(r["rows"].as_array().unwrap().len(), 72);
    assert_eq!(
        r["coverage"],
        json!({"from":"2020-01-15","to":"2025-12-31"})
    );
    assert_eq!(r["domain"], json!({"from":"2020-01-01","to":"2025-12-31"}));
    assert_eq!(sum_ms(&r["rows"]), 60);
    let selected = read(&c, json!({"rangeFrom":"2023-05-30","rangeTo":"2023-06-02"}));
    assert_eq!(selected["grain"], "day");
    assert_eq!(selected["rail"], r["rail"]);
    assert_eq!(selected["rows"].as_array().unwrap().len(), 4);
    assert_eq!(sum_ms(&selected["rows"]), 20);
    assert_eq!(selected["summary"][0]["value"], 20);
}
#[test]
fn jst_leap_month_click_unknown_and_zero() {
    let c = db();
    // A UTC timestamp at 14:59:59 (23:59:59 JST) must not bleed into the next day.
    add(&c, "extended", "2024-02-27", 86399, Some(100), "music", "A");
    add(&c, "extended", "2024-02-28", 0, Some(0), "music", "A");
    add(&c, "extended", "2024-02-29", 86399, None, "music", "A");
    add(&c, "extended", "2024-03-01", 0, Some(900), "music", "A");
    add(&c, "account", "2024-02-28", 0, Some(99999), "music", "A");
    let r = read(
        &c,
        json!({"month":"2024-02","grain":"month","rangeFrom":"2024-02-01","rangeTo":"2024-03-01"}),
    );
    assert_eq!(r["grain"], "day");
    assert_eq!(r["range"], json!({"from":"2024-02-01","to":"2024-02-29"}));
    assert_eq!(r["rows"].as_array().unwrap().len(), 29);
    let outside = row(&r, "rows", "2024-02-01");
    assert!(outside["ms"].is_null());
    assert_eq!(outside["status"], "outside");
    let zero = row(&r, "rows", "2024-02-28");
    assert_eq!(zero["ms"], 0);
    assert_eq!(zero["zero"], 1);
    assert_eq!(zero["status"], "known");
    let unknown = row(&r, "rows", "2024-02-29");
    assert!(unknown["ms"].is_null());
    assert_eq!(unknown["missing"], 1);
    assert_eq!(unknown["status"], "unknown");
    let rail = row(&r, "rail", "2024-02");
    assert_eq!(rail["ms"], 100);
    assert_eq!(rail["status"], "partial");
    assert_eq!(sum_ms(&r["rows"]), rail["ms"].as_i64().unwrap());
    assert_eq!(sum_events(&r["rows"]), 3);
    assert_eq!(r["summary"][0]["value"], 100);
    assert_eq!(r["summary"][1]["value"], 1);
}
#[test]
fn outer_filter_clips_clicked_month_and_keeps_rail() {
    let c = db();
    for (d, n, media, title) in [
        ("2024-01-31", 500, "music", "A"),
        ("2024-02-01", 600, "music", "A"),
        ("2024-02-02", 40, "music", "A"),
        ("2024-02-03", 50, "music", "B"),
        ("2024-02-04", 30, "podcast", "A"),
        ("2024-03-01", 80, "music", "A"),
    ] {
        add(&c, "account", d, 0, Some(n), media, title);
    }
    let r = read(
        &c,
        json!({"from":"2024-02-02","to":"2024-03-01","media":"music","q":"a","month":"2024-02"}),
    );
    assert_eq!(r["domain"], json!({"from":"2024-02-02","to":"2024-03-01"}));
    assert_eq!(r["range"], json!({"from":"2024-02-02","to":"2024-02-29"}));
    assert_eq!(r["rows"].as_array().unwrap().len(), 28);
    assert_eq!(r["rail"].as_array().unwrap().len(), 2);
    assert_eq!(sum_ms(&r["rows"]), 40);
    let no_match = row(&r, "rows", "2024-02-03");
    assert_eq!(no_match["status"], "empty");
    assert!(no_match["ms"].is_null());
    assert_eq!(no_match["events"], 0);
    assert_eq!(row(&r, "rail", "2024-03")["ms"], 80);
    let narrow = read(
        &c,
        json!({"from":"2024-02-02","to":"2024-02-04","month":"2024-02","media":"music"}),
    );
    assert_eq!(narrow["rows"].as_array().unwrap().len(), 3);
    assert_eq!(sum_ms(&narrow["rows"]), 90);
}
#[test]
fn auto_thresholds_weeks_and_year_boundary() {
    let c = db();
    add(&c, "extended", "2023-11-01", 0, Some(5), "music", "A");
    for (d, n) in [
        ("2023-12-31", 10),
        ("2024-01-01", 20),
        ("2024-01-07", 30),
        ("2024-01-08", 40),
        ("2024-04-01", 50),
    ] {
        add(&c, "extended", d, 0, Some(n), "music", "A");
    }
    add(&c, "extended", "2024-06-01", 0, Some(60), "music", "A");
    let a = read(&c, json!({"rangeFrom":"2024-01-01","rangeTo":"2024-03-02"}));
    assert_eq!(a["grain"], "day");
    assert_eq!(a["rows"].as_array().unwrap().len(), 62);
    let w = read(&c, json!({"rangeFrom":"2023-12-31","rangeTo":"2024-04-01"}));
    assert_eq!(w["grain"], "week");
    let first = &w["rows"][0];
    assert_eq!(first["key"], "2023-12-25");
    assert_eq!(first["from"], "2023-12-31");
    assert_eq!(first["to"], "2023-12-31");
    assert_eq!(first["ms"], 10);
    assert_eq!(row(&w, "rows", "2024-01-01")["ms"], 50);
    assert_eq!(row(&w, "rows", "2024-01-08")["ms"], 40);
    assert_eq!(w["summary"][0]["value"], 150);
    let m = read(&c, json!({"rangeFrom":"2024-01-01","rangeTo":"2024-05-06"}));
    assert_eq!(m["grain"], "month");
    assert_eq!(m["rows"][0]["from"], "2024-01-01");
    assert_eq!(
        m["rows"].as_array().unwrap().last().unwrap()["to"],
        "2024-05-06"
    );
    assert_eq!(
        read(&c, json!({"rangeFrom":"2024-01-01","rangeTo":"2024-05-05"}))["grain"],
        "week"
    );
}
#[test]
fn empty_missing_and_observed_extent() {
    let c = db();
    let empty = read(&c, json!({}));
    assert!(empty["domain"].is_null());
    assert!(empty["range"].is_null());
    assert!(empty["coverage"].is_null());
    assert_eq!(empty["rows"], json!([]));
    assert_eq!(empty["rail"], json!([]));
    assert!(empty["summary"][0]["value"].is_null());
    add(&c, "account", "2024-03-05", 0, None, "music", "A");
    add(&c, "account", "2024-03-07", 0, None, "music", "A");
    let r = read(&c, json!({"month":"2024-03"}));
    assert!(r["summary"][0]["value"].is_null());
    assert_eq!(r["summary"][3]["value"], 2);
    assert_eq!(row(&r, "rows", "2024-03-06")["status"], "empty");
    assert!(row(&r, "rows", "2024-03-06")["ms"].is_null());
    assert_eq!(row(&r, "rows", "2024-03-08")["status"], "outside");
    let outside = read(
        &c,
        json!({"from":"2025-02-01","to":"2025-02-03","grain":"day"}),
    );
    assert_eq!(outside["rows"].as_array().unwrap().len(), 3);
    assert!(outside["rows"]
        .as_array()
        .unwrap()
        .iter()
        .all(|x| x["status"] == "outside" && x["ms"].is_null()));
}
#[test]
fn reject_bad_and_huge_domains() {
    let c = db();
    add(&c, "account", "2020-01-01", 0, Some(5), "music", "A");
    for o in [
        json!({"grain":"minute"}),
        json!({"month":"2024-13"}),
        json!({"month":"2024-00"}),
        json!({"from":"2020-02-30"}),
        json!({"rangeTo":"2020-01-00"}),
        json!({"rangeFrom":"2020-01-09","rangeTo":"2020-01-08"}),
        json!({"from":"2021-01-01","to":"2020-01-01"}),
        json!({"month":"2021-10"}),
        json!({"from":"1900-01-01","to":"2050-01-01"}),
        json!({"from":"2019-01-01","to":"2021-01-01","grain":"day"}),
        json!({"media":"sql"}),
        json!({"q":123}),
    ] {
        assert!(super::query(&c, &o).is_err(), "{o}");
    }
    let clipped = read(&c, json!({"rangeFrom":"1900-01-01","rangeTo":"2020-01-10"}));
    assert_eq!(
        clipped["range"],
        json!({"from":"2020-01-01","to":"2020-01-10"})
    );
}
#[test]
fn largest_supported_calendar_year_week_key() {
    let c = db();
    add(&c, "extended", "9999-12-31", 86399, Some(11), "music", "A");
    let r = read(
        &c,
        json!({"rangeFrom":"9999-12-30","rangeTo":"9999-12-31","grain":"week"}),
    );
    assert_eq!(sum_ms(&r["rows"]), 11);
    assert_eq!(r["rows"][0]["to"], "9999-12-31");
}
#[test]
fn one_hundred_thousand_events_are_aggregated_not_returned() {
    let c = db();
    let start = midnight_jst("2024-01-01").unwrap();
    c.execute("WITH RECURSIVE n(k) AS (SELECT 0 UNION ALL SELECT k+1 FROM n WHERE k<99999) INSERT INTO plays(source,ts,ms,media,title) SELECT 'extended',?1+k*300,k%2*1000,'music','Synthetic' FROM n",params![start]).unwrap();
    add(
        &c,
        "account",
        "2024-01-01",
        0,
        Some(9999),
        "music",
        "Other source",
    );
    let r = read(&c, json!({"grain":"month","limit":100000}));
    assert_eq!(sum_events(&r["rows"]), 100000);
    assert_eq!(sum_ms(&r["rows"]), 50_000_000);
    assert!(r["rows"].as_array().unwrap().len() <= 12);
    let click = read(&c, json!({"month":"2024-02"}));
    assert_eq!(click["rows"].as_array().unwrap().len(), 29);
    assert_eq!(
        sum_ms(&click["rows"]),
        row(&r, "rail", "2024-02")["ms"].as_i64().unwrap()
    );
}

#[test]
fn clicking_a_partial_month_preserves_visible_bar_and_distinguishes_empty() {
    let c = db();
    for (d, m) in [
        ("2024-01-01", Some(100)),
        ("2024-01-17", Some(0)),
        ("2024-01-19", None),
        ("2024-01-20", Some(50)),
        ("2024-02-01", Some(800)),
    ] {
        add(&c, "extended", d, 0, m, "music", "A");
    }
    let r = read(
        &c,
        json!({"rangeFrom":"2024-01-17","rangeTo":"2024-02-02","grain":"month"}),
    );
    let jan = row(&r, "rows", "2024-01");
    assert_eq!(jan["from"], "2024-01-17");
    assert_eq!(jan["ms"], 50);
    let days = read(
        &c,
        json!({"rangeFrom":"2024-01-17","rangeTo":"2024-02-02","month":"2024-01"}),
    );
    assert_eq!(
        days["range"],
        json!({"from":"2024-01-17","to":"2024-01-31"})
    );
    assert_eq!(days["rail"], r["rail"]);
    assert_eq!(days["rows"].as_array().unwrap().len(), 15);
    assert_eq!(sum_ms(&days["rows"]), jan["ms"].as_i64().unwrap());
    assert_eq!(row(&days, "rows", "2024-01-17")["ms"], 0);
    assert_eq!(row(&days, "rows", "2024-01-17")["status"], "known");
    assert!(row(&days, "rows", "2024-01-18")["ms"].is_null());
    assert_eq!(row(&days, "rows", "2024-01-18")["status"], "empty");
    assert!(row(&days, "rows", "2024-01-19")["ms"].is_null());
    assert_eq!(row(&days, "rows", "2024-01-19")["status"], "unknown");
    assert!(super::query(
        &c,
        &json!({"rangeFrom":"2024-02-01","rangeTo":"2024-02-02","month":"2024-01"})
    )
    .is_err());
}
