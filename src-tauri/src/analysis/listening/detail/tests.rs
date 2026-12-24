//! Anonymous deterministic data; never reads a personal profile.
use super::*;
use rusqlite::params;

const A: &str = "spotify:track:AAAAAAAAAAAAAAAAAAAAAA";
const B: &str = "spotify:track:BBBBBBBBBBBBBBBBBBBBBB";
const EP: &str = "spotify:episode:CCCCCCCCCCCCCCCCCCCCCC";
fn fixture() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    c.execute_batch("CREATE TABLE sources(kind TEXT PRIMARY KEY);
      CREATE TABLE plays(id INTEGER PRIMARY KEY,source TEXT,ts INTEGER,ms INTEGER,media TEXT,uri TEXT,title TEXT,artist TEXT,album TEXT,skipped INTEGER,shuffle INTEGER,offline INTEGER,platform TEXT,reason_start TEXT,reason_end TEXT);
      CREATE INDEX plays_source_time ON plays(source,ts);
      CREATE INDEX plays_uri_time ON plays(uri,ts);
      CREATE VIEW history AS SELECT * FROM plays WHERE source=CASE WHEN EXISTS(SELECT 1 FROM plays WHERE source='extended') THEN 'extended' ELSE 'account' END;
      CREATE TABLE saved(uri TEXT,kind TEXT,title TEXT,artist TEXT,album TEXT);
      CREATE TABLE playlist_items(list_id INTEGER,uri TEXT,title TEXT,artist TEXT,album TEXT,added_date TEXT);
      CREATE TABLE wrapped(year INTEGER,metric TEXT,rank INTEGER,uri TEXT,label TEXT,value REAL);").unwrap();
    c
}
fn add(
    c: &Connection,
    source: &str,
    day: &str,
    seconds: i64,
    ms: Option<i64>,
    media: &str,
    uri: Option<&str>,
    title: Option<&str>,
    artist: Option<&str>,
    album: Option<&str>,
) -> i64 {
    c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist,album) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![source,super::super::midnight_jst(day).unwrap()+seconds,ms,media,uri,title,artist,album]).unwrap();
    c.last_insert_rowid()
}
fn song(c: &Connection, day: &str, ms: Option<i64>, uri: &str, title: &str) -> i64 {
    add(
        c,
        "extended",
        day,
        0,
        ms,
        "music",
        Some(uri),
        Some(title),
        Some("Alpha"),
        Some("First album"),
    )
}
fn ask(c: &Connection, v: &str, o: Value) -> Value {
    query(c, v, &o).unwrap()
}

#[test]
fn exact_uri_lifetime_scope_and_sources_never_mix() {
    let c = fixture();
    let id = song(&c, "2024-01-31", Some(29_999), A, "Old title");
    song(&c, "2024-02-01", Some(30_000), A, "New title");
    song(&c, "2024-02-01", Some(0), A, "New title");
    song(&c, "2024-02-29", None, A, "New title");
    song(&c, "2024-03-01", Some(100_000), B, "New title");
    add(
        &c,
        "account",
        "2024-02-01",
        0,
        Some(900_000),
        "music",
        Some(A),
        Some("Old title"),
        Some("Alpha"),
        Some("First album"),
    );
    c.execute_batch("INSERT INTO sources VALUES('account'),('extended');UPDATE plays SET platform='windows',skipped=0,reason_start='playbtn' WHERE id=1;UPDATE plays SET platform='android',skipped=1,reason_end='fwdbtn' WHERE id=2;").unwrap();
    c.execute(
        "INSERT INTO saved VALUES(?1,'track','Stored','Alpha','First album')",
        params![A],
    )
    .unwrap();
    c.execute("INSERT INTO playlist_items VALUES(1,?1,'X','Alpha','First album',NULL),(1,?1,'X','Alpha','First album',NULL),(2,?1,'X','Alpha','First album',NULL)",params![A]).unwrap();
    let r = ask(
        &c,
        "track_detail",
        json!({"eventId":id,"uri":A,"from":"2024-02-01","to":"2024-02-29","limit":1}),
    );
    assert_eq!(r["subject"]["uri"], A);
    assert_eq!(r["subject"]["identity"], "uri");
    assert_eq!(r["selectedEvent"]["id"], id);
    assert_eq!(r["stats"]["events"], 3);
    assert_eq!(r["stats"]["plays"], 1);
    assert_eq!(r["stats"]["plays30"], 1);
    assert_eq!(r["stats"]["ms"], 30_000);
    assert_eq!(r["stats"]["zero"], 1);
    assert_eq!(r["stats"]["missing"], 1);
    assert_eq!(r["stats"]["firstAt"], "2024-02-01 00:00:00");
    assert_eq!(r["stats"]["lastAt"], "2024-02-29 00:00:00");
    assert_eq!(r["lifetimeStats"]["source"], "extended");
    assert_eq!(r["stats"]["sourceLabel"], "長期履歴");
    assert_eq!(r["subject"]["metadataSource"], "extended");
    assert_eq!(r["lifetimeStats"]["events"], 4);
    assert_eq!(r["lifetimeStats"]["plays"], 2);
    assert_eq!(r["lifetimeStats"]["ms"], 59_999);
    assert_eq!(r["lifetimeStats"]["days"], 2);
    assert_eq!(r["lifetimeStats"]["revisits"], 1);
    assert_eq!(r["stats"]["saved"], true);
    assert_eq!(r["stats"]["playlistCount"], 2);
    assert_eq!(r["total"], 3);
    assert_eq!(r["rows"].as_array().unwrap().len(), 1);
    assert_eq!(r["monthly"][0]["key"], "2024-02");
    assert_eq!(r["monthly"][0]["ms"], 30_000);
    assert_eq!(r["years"][0]["key"], "2024");
    assert_eq!(r["topMonths"][0]["key"], "2024-02");
    let platforms = r["breakdown"]["platform"].as_array().unwrap();
    assert!(platforms
        .iter()
        .any(|x| x["key"].is_null() && x["count"] == 2));
    assert!(platforms
        .iter()
        .any(|x| x["key"] == "android" && x["count"] == 1));
    assert!(r["rows"][0]["recordKey"]["opts"]["id"].is_number());
    let filtered = ask(&c, "track_detail", json!({"uri":A,"q":"Old title"}));
    assert_eq!(filtered["total"], 1);
    assert_eq!(filtered["stats"]["events"], 4);
}
#[test]
fn uri_less_names_are_exact_reference_groups_or_one_record() {
    let c = fixture();
    let id = add(
        &c,
        "account",
        "2024-01-01",
        0,
        Some(12),
        "music",
        None,
        Some("Same"),
        Some("Alpha"),
        None,
    );
    add(
        &c,
        "account",
        "2024-01-02",
        0,
        Some(20),
        "music",
        None,
        Some("Same"),
        Some("Alpha"),
        None,
    );
    add(
        &c,
        "account",
        "2024-01-02",
        1,
        Some(500),
        "music",
        Some(A),
        Some("Same"),
        Some("Alpha"),
        None,
    );
    add(
        &c,
        "account",
        "2024-01-02",
        2,
        Some(700),
        "music",
        None,
        Some("Same"),
        Some("Alpha"),
        Some("Separate"),
    );
    add(
        &c,
        "account",
        "2024-01-02",
        3,
        Some(900),
        "music",
        None,
        Some("Same"),
        Some("Beta"),
        None,
    );
    add(
        &c,
        "account",
        "2024-01-02",
        4,
        Some(1100),
        "podcast",
        None,
        Some("Same"),
        Some("Alpha"),
        None,
    );
    let unknown = add(
        &c,
        "account",
        "2024-01-02",
        5,
        None,
        "music",
        None,
        Some("Only title"),
        None,
        None,
    );
    add(
        &c,
        "account",
        "2024-01-02",
        6,
        Some(2000),
        "music",
        None,
        Some("Only title"),
        None,
        None,
    );
    let r = ask(&c, "track_detail", json!({"eventId":id}));
    assert_eq!(r["subject"]["identity"], "fields");
    assert_eq!(r["stats"]["events"], 2);
    assert_eq!(r["stats"]["ms"], 32);
    assert!(r["stats"]["saved"].is_null());
    let opts = r["subject"]["detailKey"]["opts"].clone();
    assert_eq!(ask(&c, "track_detail", opts)["stats"]["ms"], 32);
    let s = ask(&c, "track_detail", json!({"eventId":unknown}));
    assert_eq!(s["subject"]["identity"], "event");
    assert_eq!(s["stats"]["events"], 1);
    assert!(s["stats"]["ms"].is_null());
}
#[test]
fn artist_album_navigation_exact_media_and_real_rows() {
    let c = fixture();
    song(&c, "2024-01-01", Some(20), A, "Song A");
    song(&c, "2024-01-02", Some(40), B, "Song B");
    add(
        &c,
        "extended",
        "2024-01-03",
        0,
        Some(900),
        "music",
        None,
        Some("Other"),
        Some("Alpha"),
        Some("Different"),
    );
    add(
        &c,
        "extended",
        "2024-01-03",
        1,
        Some(1100),
        "music",
        None,
        Some("Other"),
        Some("Beta"),
        Some("First album"),
    );
    add(
        &c,
        "extended",
        "2024-01-03",
        2,
        Some(1300),
        "podcast",
        Some(EP),
        Some("Show episode"),
        Some("Alpha"),
        Some("First album"),
    );
    let a = ask(
        &c,
        "artist_detail",
        json!({"media":"music","artist":"Alpha"}),
    );
    assert_eq!(a["stats"]["ms"], 960);
    assert_eq!(a["subject"]["identity"], "artist");
    assert_eq!(a["subject"]["title"], "Alpha");
    let b = ask(
        &c,
        "album_detail",
        json!({"media":"music","artist":"Alpha","album":"First album"}),
    );
    assert_eq!(b["stats"]["ms"], 60);
    assert_eq!(b["related"]["tracks"].as_array().unwrap().len(), 2);
    assert!(b["related"]["tracks"][0]["detailKey"]["opts"]["uri"].is_string());
    assert_eq!(b["subject"]["links"]["artist"]["opts"]["artist"], "Alpha");
}
#[test]
fn event_route_and_invalid_identity_are_fail_closed() {
    let c = fixture();
    let id = song(&c, "2024-02-29", Some(10), A, "Track");
    let r = ask(&c, "play_detail", json!({"id":id}));
    assert_eq!(r["event"]["id"], id);
    assert_eq!(r["event"]["detailKey"]["opts"]["eventId"], id);
    assert_eq!(r["target"]["opts"]["uri"], A);
    assert!(ask(&c, "play_detail", json!({"id":999}))["event"].is_null());
    for (v, o) in [
        ("track_detail", json!({"uri":"https://example.org"})),
        ("track_detail", json!({"uri":"spotify:track:short"})),
        ("track_detail", json!({"eventId":id,"uri":B})),
        ("play_detail", json!({"id":-1})),
        (
            "track_detail",
            json!({"media":"music","title":"X","artist":"Y"}),
        ),
        ("track_detail", json!({"uri":A,"from":"2024-02-30"})),
        ("artist_detail", json!({"media":"all","artist":"Al"})),
        (
            "album_detail",
            json!({"media":"music","album":"First album"}),
        ),
    ] {
        assert!(query(&c, v, &o).is_err(), "{v}: {o}");
    }
}
#[test]
fn account_snapshot_and_wrapped_are_separate_from_history() {
    let c = fixture();
    c.execute_batch("INSERT INTO sources VALUES('account')")
        .unwrap();
    c.execute(
        "INSERT INTO saved VALUES(?1,'track','Stored only','Alpha','Album')",
        params![A],
    )
    .unwrap();
    c.execute(
        "INSERT INTO wrapped VALUES(2024,'top_track',2,?1,NULL,14)",
        params![A],
    )
    .unwrap();
    let r = ask(&c, "track_detail", json!({"uri":A}));
    assert_eq!(r["subject"]["title"], "Stored only");
    assert_eq!(r["subject"]["metadataSource"], "saved");
    assert!(r["stats"]["source"].is_null());
    assert_eq!(r["stats"]["events"], 0);
    assert!(r["stats"]["ms"].is_null());
    assert_eq!(r["stats"]["saved"], true);
    assert_eq!(r["official"][0]["year"], 2024);
    assert_eq!(r["official"][0]["value"], 14.0);
    let unknown = ask(&c, "track_detail", json!({"uri":B}));
    assert!(unknown["subject"]["title"].is_null());
    assert_eq!(unknown["stats"]["saved"], false);
    assert_eq!(unknown["total"], 0);
}
#[test]
fn previous_overview_timeline_and_ranking_links_are_additive() {
    let c = fixture();
    song(&c, "2024-01-01", Some(5000), A, "Jan top");
    song(&c, "2024-02-01", Some(7000), B, "Feb top");
    add(
        &c,
        "account",
        "2024-02-01",
        0,
        Some(999_999),
        "music",
        Some(A),
        Some("A"),
        Some("Alpha"),
        Some("Album"),
    );
    let mut overview = json!({"rows":[],"summary":[{"value":12000}]});
    augment(&c, "overview", &json!({}), &mut overview).unwrap();
    assert_eq!(overview["topTrack"]["uri"], B);
    assert_eq!(overview["topArtist"]["ms"], 12000);
    assert_eq!(overview["summary"][0]["value"], 12000);
    assert_eq!(overview["coverageSources"][0]["source"], "extended");
    assert_eq!(overview["coverageSources"][1]["source"], "account");
    let mut timeline = json!({"range":{"from":"2024-01-01","to":"2024-01-31"},"rows":[]});
    augment(&c, "timeline", &json!({}), &mut timeline).unwrap();
    assert_eq!(timeline["topTrack"]["uri"], A);
    assert_eq!(timeline["topTrack"]["ms"], 5000);
    assert_eq!(timeline["coverageSources"][1]["selectedEvents"], 0);
    let mut rank = json!({"rows":[{"uri":A,"title":"Jan top","artist":"Alpha","album":"First album","artworkMedia":"music","plays":1,"plays30":0,"ms":5000}],"columns":[]});
    augment(&c, "rankings", &json!({"group":"track"}), &mut rank).unwrap();
    assert_eq!(rank["rows"][0]["detailKey"]["opts"]["uri"], A);
    assert!(rank["rows"][0]["links"]["artist"].is_null());
    assert_eq!(rank["rows"][0]["ms"], 5000);
    assert!(rank["rows"][0]["saved"].is_null());
    assert_eq!(rank["columns"][0]["key"], "plays30");
}
#[test]
fn hundred_thousand_rows_bounded_and_literal_search() {
    let c = fixture();
    let start = super::super::midnight_jst("2024-01-01").unwrap();
    c.execute("WITH RECURSIVE n(k) AS (SELECT 0 UNION ALL SELECT k+1 FROM n WHERE k<99999) INSERT INTO plays(source,ts,ms,media,uri,title,artist,album) SELECT 'extended',?1+k*300,30000,'music',?2,'100%_literal','Alpha','Album' FROM n",params![start,A]).unwrap();
    let r = ask(
        &c,
        "track_detail",
        json!({"uri":A,"limit":999999,"offset":10000,"q":"%_"}),
    );
    assert_eq!(r["total"], 100000);
    assert_eq!(r["stats"]["plays30"], 100000);
    assert_eq!(r["stats"]["ms"], 3_000_000_000_i64);
    assert_eq!(r["rows"].as_array().unwrap().len(), 200);
    assert!(r["monthly"].as_array().unwrap().len() <= 12);
    assert!(r["breakdown"]["platform"].as_array().unwrap().len() == 1);
    assert_eq!(r["breakdown"]["platform"][0]["count"], 100000);
}

#[test]
fn malformed_uri_and_non_music_never_generate_wrong_artwork_or_merge_names() {
    let c = fixture();
    let bad = add(
        &c,
        "extended",
        "2024-01-01",
        0,
        Some(12),
        "music",
        Some("invalid:uri"),
        Some("Same"),
        Some("Alpha"),
        None,
    );
    add(
        &c,
        "extended",
        "2024-01-01",
        1,
        Some(999),
        "music",
        None,
        Some("Same"),
        Some("Alpha"),
        None,
    );
    let v = add(
        &c,
        "extended",
        "2024-01-02",
        0,
        Some(15),
        "video",
        Some(A),
        Some("Video"),
        Some("Alpha"),
        None,
    );
    let invalid = ask(&c, "track_detail", json!({"eventId":bad}));
    assert_eq!(invalid["subject"]["identity"], "event");
    assert_eq!(invalid["stats"]["events"], 1);
    assert_eq!(invalid["stats"]["ms"], 12);
    let video = ask(&c, "track_detail", json!({"eventId":v}));
    assert!(video["subject"]["artworkKey"].is_null());
    assert!(video["rows"][0]["artworkKey"].is_null());
}
