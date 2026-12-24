//! Synthetic identities only. Never opens a user profile.
use super::*;
use rusqlite::params;

const A: &str = "spotify:track:AAAAAAAAAAAAAAAAAAAAAA";
const B: &str = "spotify:track:BBBBBBBBBBBBBBBBBBBBBB";
const C: &str = "spotify:track:CCCCCCCCCCCCCCCCCCCCCC";
const AL_A: &str = "spotify:album:AAAAAAAAAAAAAAAAAAAAAA";
const AL_B: &str = "spotify:album:BBBBBBBBBBBBBBBBBBBBBB";
fn fixture() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    c.execute_batch("CREATE TABLE plays(id INTEGER PRIMARY KEY,source TEXT,ts INTEGER,ms INTEGER,media TEXT,uri TEXT,title TEXT,artist TEXT,album TEXT,skipped INTEGER,shuffle INTEGER,offline INTEGER,platform TEXT,reason_start TEXT,reason_end TEXT);
        CREATE VIEW history AS SELECT * FROM plays WHERE source='extended';
        CREATE TABLE saved(uri TEXT,kind TEXT,title TEXT,artist TEXT,album TEXT);
        CREATE TABLE playlist_items(list_id INTEGER,uri TEXT,title TEXT,artist TEXT,album TEXT,added_date TEXT);
        CREATE TABLE wrapped(year INTEGER,metric TEXT,rank INTEGER,uri TEXT,label TEXT,value REAL);").unwrap();
    c
}
fn row(
    c: &Connection,
    uri: Option<&str>,
    media: &str,
    artist: Option<&str>,
    album: Option<&str>,
    ts: i64,
) {
    c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist,album) VALUES('extended',?1,1000,?2,?3,'Same title',?4,?5)",params![ts,media,uri,artist,album]).unwrap();
}
fn saved(c: &Connection, uri: &str, kind: &str, artist: &str, album: &str) {
    c.execute(
        "INSERT INTO saved VALUES(?1,?2,?3,?4,?3)",
        params![uri, kind, album, artist],
    )
    .unwrap();
}
fn ask(c: &Connection, view: &str, o: Value) -> Value {
    super::super::query(c, view, &o).unwrap()
}
fn by_uri<'a>(r: &'a Value, uri: &str) -> &'a Value {
    r["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["uri"] == uri)
        .unwrap()
}
#[test]
fn same_title_distinct_track_ids_and_album_groups() {
    let c = fixture();
    row(&c, Some(A), "music", Some("Alpha"), Some("Shared"), 0);
    row(&c, Some(B), "music", Some("Beta"), Some("Shared"), 1);
    let r = ask(&c, "rankings", json!({}));
    assert_eq!(r["total"], 2);
    assert_eq!(
        by_uri(&r, A)["artworkKey"],
        json!({"track":A,"artist":"Alpha","album":"Shared"})
    );
    assert_eq!(
        by_uri(&r, B)["artworkKey"],
        json!({"track":B,"artist":"Beta","album":"Shared"})
    );
    let albums = ask(&c, "rankings", json!({"group":"album"}));
    assert_eq!(albums["total"], 2);
    for item in albums["rows"].as_array().unwrap() {
        assert!(item["artworkKey"]["track"].is_null());
        assert_eq!(item["artworkKey"]["artist"], item["artist"]);
        assert_eq!(item["artworkKey"]["album"], "Shared");
    }
    assert!(ask(&c, "rankings", json!({"group":"artist"}))["rows"][0]["artworkKey"].is_null());
}
#[test]
fn conflict_does_not_mix_album_and_artist_across_variants() {
    let c = fixture();
    row(&c, Some(A), "music", Some("Artist Z"), Some("Album A"), 0);
    row(
        &c,
        Some(A),
        "music",
        Some("Artist A"),
        Some("Album Z"),
        86400,
    );
    row(
        &c,
        Some(B),
        "music",
        Some("Artist B"),
        Some("Album B"),
        86401,
    );
    // A later row with a different release outside the selected date range still makes a
    // grouped recording ambiguous. The original ranking and time totals are preserved.
    let r = ask(
        &c,
        "rankings",
        json!({"from":"1970-01-01","to":"1970-01-01"}),
    );
    assert_eq!(r["total"], 1);
    assert_eq!(r["rows"][0]["plays"], 1);
    assert_eq!(r["rows"][0]["artworkKey"], json!({"track":A}));
    for item in ask(&c, "history", json!({}))["rows"].as_array().unwrap() {
        if item["uri"] == A {
            assert_eq!(item["artworkKey"], json!({"track":A}));
        }
    }
    // Discovery's selected-label record is not sufficient authority if another local
    // library record has different explicit album metadata.
    saved(&c, B, "track", "Artist B", "Different release");
    let mut result =
        json!({"rows":[{"uri":B,"title":"Same title","artist":"Artist B","album":"Album B"}]});
    attach(&c, "discovery", &json!({}), &mut result).unwrap();
    assert_eq!(result["rows"][0]["artworkKey"], json!({"track":B}));
}
#[test]
fn missing_identity_and_non_music_do_not_guess() {
    let c = fixture();
    row(&c, Some(A), "music", Some("Alpha"), None, 0);
    row(&c, None, "music", Some("Alpha"), Some("Explicit album"), 1);
    row(&c, None, "music", None, Some("Unknown artist"), 2);
    row(
        &c,
        Some(B),
        "podcast",
        Some("Show"),
        Some("Album-like text"),
        3,
    );
    row(
        &c,
        Some("spotify:track:invalid"),
        "music",
        Some("Alpha"),
        Some("Invalid identity"),
        4,
    );
    let h = ask(&c, "history", json!({}));
    assert_eq!(by_uri(&h, A)["artworkKey"], json!({"track":A}));
    assert!(by_uri(&h, B)["artworkKey"].is_null());
    assert!(by_uri(&h, "spotify:track:invalid")["artworkKey"].is_null());
    assert_eq!(
        h["rows"][3]["artworkKey"],
        json!({"artist":"Alpha","album":"Explicit album"})
    );
    assert!(h["rows"][2]["artworkKey"].is_null());
    let r = ask(&c, "rankings", json!({"group":"album"}));
    assert!(r["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["title"] == "Album-like text")
        .unwrap()["artworkKey"]
        .is_null());
}
#[test]
fn known_album_uri_collision_prohibits_name_pair_but_not_exact_album() {
    let c = fixture();
    row(&c, Some(A), "music", Some("Alpha"), Some("Album"), 0);
    saved(&c, AL_A, "album", "Alpha", "Album");
    saved(&c, AL_B, "album", "Alpha", "Album");
    let rankings = ask(&c, "rankings", json!({"group":"album"}));
    assert!(rankings["rows"][0]["artworkKey"].is_null());
    assert_eq!(
        ask(&c, "rankings", json!({}))["rows"][0]["artworkKey"],
        json!({"track":A})
    );
    let library = ask(&c, "library", json!({"kind":"album"}));
    assert_eq!(by_uri(&library, AL_A)["artworkKey"], json!({"album":AL_A}));
    assert_eq!(by_uri(&library, AL_B)["artworkKey"], json!({"album":AL_B}));
}
#[test]
fn saved_tracks_playlist_wrapped_and_discovery_use_only_explicit_metadata() {
    let c = fixture();
    saved(&c, A, "track", "Alpha", "Album");
    c.execute(
        "INSERT INTO playlist_items VALUES(1,?1,'Song','Alpha','Album',NULL)",
        params![A],
    )
    .unwrap();
    c.execute("INSERT INTO wrapped VALUES(2025,'top_track',1,?1,'Song',1),(2025,'top_album',1,?2,NULL,NULL)",params![A,AL_A]).unwrap();
    assert_eq!(
        ask(&c, "library", json!({}))["rows"][0]["artworkKey"],
        json!({"track":A,"album":"Album","artist":"Alpha"})
    );
    assert_eq!(
        ask(&c, "playlists", json!({"listId":1}))["rows"][0]["artworkKey"],
        json!({"track":A,"album":"Album","artist":"Alpha"})
    );
    assert!(ask(&c, "playlists", json!({}))["rows"][0]["artworkKey"].is_null());
    let w = ask(&c, "wrapped", json!({}));
    assert_eq!(by_uri(&w, A)["artworkKey"], json!({"track":A}));
    assert_eq!(by_uri(&w, AL_A)["artworkKey"], json!({"album":AL_A}));
    let mut r = json!({"rows":[{"uri":A,"artist":"Alpha","album":null},{"uri":C,"artist":"Alpha","album":"Unobserved"}]});
    attach(&c, "discovery", &json!({}), &mut r).unwrap();
    assert_eq!(r["rows"][0]["artworkKey"], json!({"track":A}));
    assert_eq!(r["rows"][1]["artworkKey"], json!({"track":C}));
}

#[test]
fn album_like_uri_in_display_name_does_not_become_exact_album_id() {
    let c = fixture();
    row(&c, Some(A), "music", Some("Alpha"), Some(AL_A), 0);
    saved(&c, AL_A, "album", "Unrelated artist", "Actual album");
    assert_eq!(
        ask(&c, "rankings", json!({}))["rows"][0]["artworkKey"],
        json!({"track":A,"artist":"Alpha","album":AL_A})
    );
    assert_eq!(
        ask(&c, "rankings", json!({"group":"album"}))["rows"][0]["artworkKey"],
        json!({"artist":"Alpha","album":AL_A})
    );
    assert_eq!(
        ask(&c, "library", json!({"kind":"album"}))["rows"][0]["artworkKey"],
        json!({"album":AL_A})
    );
}

#[test]
fn conflicting_known_part_in_incomplete_metadata_is_ambiguity() {
    let c = fixture();
    row(&c, Some(A), "music", Some("Alpha"), Some("Album"), 0);
    row(&c, Some(A), "music", Some("Zeta"), None, 86400);
    row(&c, Some(B), "music", Some("Alpha"), Some("Album"), 1);
    row(&c, Some(B), "music", None, Some("Another release"), 86400);
    row(&c, Some(C), "music", Some("Alpha"), Some("Album"), 2);
    row(&c, Some(C), "music", Some("Alpha"), None, 86400);
    let r = ask(
        &c,
        "rankings",
        json!({"from":"1970-01-01","to":"1970-01-01"}),
    );
    assert_eq!(by_uri(&r, A)["artworkKey"], json!({"track":A}));
    assert_eq!(by_uri(&r, B)["artworkKey"], json!({"track":B}));
    assert_eq!(
        by_uri(&r, C)["artworkKey"],
        json!({"track":C,"artist":"Alpha","album":"Album"})
    );
}
