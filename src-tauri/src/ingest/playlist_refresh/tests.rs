use super::*;
use rusqlite::OpenFlags;
use std::{fs, io::Write, sync::atomic::Ordering};
use tempfile::TempDir;
use zip::write::SimpleFileOptions;

const A: &str = "spotify:track:AAAAAAAAAAAAAAAAAAAAAA";
const B: &str = "spotify:track:BBBBBBBBBBBBBBBBBBBBBB";
const P: &str = "spotify:playlist:PPPPPPPPPPPPPPPPPPPPPP";
const Q: &str = "spotify:playlist:QQQQQQQQQQQQQQQQQQQQQQ";
fn track(uri: &str, name: &str, date: &str) -> Value {
    json!({"track":{"trackUri":uri,"trackName":name,"artistName":"Anonymous Artist",
        "albumName":"Anonymous Album"},"addedDate":date})
}
fn make_zip(p: &Path, members: &[(&str, Value)]) {
    let mut z = zip::ZipWriter::new(fs::File::create(p).unwrap());
    for (name, value) in members {
        z.start_file(*name, SimpleFileOptions::default()).unwrap();
        serde_json::to_writer(&mut z, value).unwrap();
    }
    z.finish().unwrap();
}
fn make_raw_zip(p: &Path, members: &[(&str, &str)]) {
    let mut z = zip::ZipWriter::new(fs::File::create(p).unwrap());
    for (name, value) in members {
        z.start_file(*name, SimpleFileOptions::default()).unwrap();
        z.write_all(value.as_bytes()).unwrap();
    }
    z.finish().unwrap();
}
fn fresh_db() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    super::super::init(&c).unwrap();
    c
}
fn import(c: &mut Connection, p: &Path) {
    super::super::import(
        c,
        &[p.to_path_buf()],
        &mut |_, _, _| {},
        &AtomicBool::new(false),
    )
    .unwrap();
}
fn legacy(c: &Connection) {
    c.execute_batch(
        "DROP TABLE IF EXISTS main.playlist_lists;
      DROP TABLE IF EXISTS main.playlist_origin;
      DROP INDEX IF EXISTS main.playlist_list_id;",
    )
    .unwrap();
}
fn preview_fixture(c: &Connection, p: &Path) -> Value {
    preview(c, p, &mut |_, _, _| {}, &AtomicBool::new(false)).unwrap()
}
fn apply(c: &mut Connection, p: &Path, v: &Value) -> Value {
    commit(c, p, v, &mut |_, _, _| {}, &AtomicBool::new(false)).unwrap()
}
fn preview_err(c: &Connection, p: &Path) -> String {
    preview(c, p, &mut |_, _, _| {}, &AtomicBool::new(false)).unwrap_err()
}
fn metadata(c: &Connection) -> Vec<(i64, Option<String>, Option<String>)> {
    let mut st = c
        .prepare("SELECT list_id,name,uri FROM main.playlist_lists ORDER BY list_id")
        .unwrap();
    let rows = st
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    rows
}
fn items(
    c: &Connection,
) -> Vec<(
    i64,
    i64,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
)> {
    let mut st=c.prepare("SELECT rowid,list_id,uri,title,artist,album,added_date FROM main.playlist_items ORDER BY rowid").unwrap();
    let rows = st
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
            ))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    rows
}
fn members() -> Vec<(&'static str, Value)> {
    let sequence = json!([
        track(A, "Anonymous A", "2024-01-01"),
        track(B, "Anonymous B", "2024-01-02"),
        track(A, "Anonymous A", "2024-01-01")
    ]);
    vec![
        (
            "Spotify Account Data/Playlist1.json",
            json!({"playlists":[
                {"name":"匿名 🎧","playlistUri":P,"items":sequence.clone(),"description":"PRIVATE_DESCRIPTION_SENTINEL"},
                {"name":"匿名空リスト","items":[]}
            ]}),
        ),
        (
            "Spotify Account Data/Playlist2.json",
            json!({"playlists":[
                {"name":"匿名 🎧","uri":Q,"items":sequence},
                {"name":"未対応項目","items":[{"track":null}]}
            ]}),
        ),
        (
            "Spotify Account Data/StreamingHistory_music_0.json",
            json!([
                {"endTime":"2024-01-01 00:00","trackName":"Anonymous A","artistName":"Anonymous Artist","msPlayed":0}
            ]),
        ),
        (
            "Spotify Account Data/YourLibrary.json",
            json!({"tracks":[{"uri":A,"track":"Anonymous A"}]}),
        ),
    ]
}

#[test]
fn fresh_import_preserves_empty_names_unicode_same_names_and_only_explicit_uris() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("fresh.zip");
    let xss = "<img src=x onerror=alert(1)>";
    make_zip(
        &p,
        &[(
            "Playlist1.json",
            json!({"playlists":[
                {"name":"  漢字🎧  ","playlistUri":P,"items":[track(A,"Anonymous A","2024-01-01"),track(A,"Anonymous A","2024-01-01")]},
                {"name":"  漢字🎧  ","uri":Q,"items":[]},
                {"name":null,"playlistUri":"spotify:track:AAAAAAAAAAAAAAAAAAAAAA","items":[]},
                {"name":"","playlistUri":P,"uri":Q,"items":[]},
                {"name":"　 ","playlistUri":" Spotify:playlist:PPPPPPPPPPPPPPPPPPPPPP","items":[]},
                {"name":xss,"playlistId":"PPPPPPPPPPPPPPPPPPPPPP","description":"PRIVATE_DESCRIPTION_SENTINEL","items":[{"track":null}]},
                {"name":"Bad\nControl","items":[]},
                {"name":123,"items":[]},
                {"name":"x".repeat(2049),"items":[]},
                {"items":[]}
            ]}),
        )],
    );
    let mut c = fresh_db();
    import(&mut c, &p);
    let rows = metadata(&c);
    assert_eq!(rows.len(), 10);
    assert_eq!(rows[0], (1, Some("  漢字🎧  ".into()), Some(P.into())));
    assert_eq!(rows[1], (2, Some("  漢字🎧  ".into()), Some(Q.into())));
    assert_eq!(rows[2], (3, None, None));
    assert_eq!(rows[3], (4, Some("".into()), None));
    assert_eq!(rows[4], (5, Some("　 ".into()), None));
    assert_eq!(rows[5], (6, Some(xss.into()), None));
    for row in rows.iter().skip(6) {
        assert_eq!(row.1, None);
        assert_eq!(row.2, None);
    }
    assert_eq!(items(&c).len(), 2);
    assert_eq!(items(&c)[0].1, 1);
    assert_eq!(items(&c)[1].1, 1);
    assert_eq!(
        count(&c, "SELECT count(*) FROM main.playlist_origin").unwrap(),
        1
    );
    // Metadata remains literal text, not executable markup, and properties
    // such as descriptions/IDs are not stored or returned by this operation.
    let r = preview_fixture(&c, &p);
    assert_eq!(r["match"], "known_playlist_zip");
    assert_eq!(r["namedLists"], 3);
    assert_eq!(r["missingNames"], 7);
    assert_eq!(r["emptyLists"], 9);
    assert_eq!(r["heldEmptyLists"], 0);
    assert_eq!(r["noChange"], true);
    assert!(!r.to_string().contains(xss));
    assert!(!r.to_string().contains("PRIVATE_DESCRIPTION_SENTINEL"));
    assert_eq!(apply(&mut c, &p, &r), r);
    assert_eq!(metadata(&c), rows);
}

#[test]
fn legacy_readonly_preview_exact_multiple_partitions_and_atomic_restore() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("account.zip");
    let db = tmp.path().join("legacy.sqlite3");
    make_zip(&p, &members());
    let original_zip = fs::read(&p).unwrap();
    let original_items;
    {
        let mut c = Connection::open(&db).unwrap();
        super::super::init(&c).unwrap();
        import(&mut c, &p);
        original_items = items(&c);
        legacy(&c);
        c.execute_batch("CREATE TABLE marks(key TEXT PRIMARY KEY); INSERT INTO marks VALUES('anonymous-mark');
          CREATE TABLE artwork_fixture(id INTEGER PRIMARY KEY,value BLOB); INSERT INTO artwork_fixture VALUES(7,x'1234');
          INSERT INTO wrapped(year,metric,value) VALUES(2024,'total_ms',42);
          INSERT INTO sources VALUES('technical');
          INSERT INTO tech(event_id,ts,kind,metric,value) VALUES(9,1704067200,'AudioFileSelection','event',1);").unwrap();
    }
    let before = fs::read(&db).unwrap();
    let read = Connection::open_with_flags(&db, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let r = preview_fixture(&read, &p);
    assert_eq!(r["lists"], 4);
    assert_eq!(r["items"], 6);
    assert_eq!(r["namedLists"], 4);
    assert_eq!(r["missingNames"], 0);
    assert_eq!(r["emptyLists"], 2);
    assert_eq!(r["heldEmptyLists"], 2);
    assert_eq!(r["alreadyKnown"], 0);
    assert_eq!(r["toRestore"], 2);
    assert_eq!(r["restorableNamedLists"], 2);
    assert_eq!(r["match"], "normalized_items");
    assert_eq!(r["knownAccountReceipt"], true);
    assert_eq!(r["accountVerified"], false);
    assert_eq!(r["changed"], true);
    assert!(!r.to_string().contains("匿名"));
    assert!(!r.to_string().contains(P));
    assert!(!table(&read, "playlist_lists").unwrap());
    assert!(!table(&read, "playlist_origin").unwrap());
    drop(read);
    assert_eq!(fs::read(&db).unwrap(), before);
    let mut c = Connection::open(&db).unwrap();
    apply(&mut c, &p, &r);
    assert_eq!(items(&c), original_items);
    assert_eq!(
        metadata(&c),
        vec![
            (1, Some("匿名 🎧".into()), Some(P.into())),
            (3, Some("匿名 🎧".into()), Some(Q.into()))
        ]
    );
    assert_eq!(
        count(&c, "SELECT count(*) FROM main.playlist_origin").unwrap(),
        1
    );
    for tbl in [
        "plays",
        "saved",
        "wrapped",
        "tech",
        "marks",
        "artwork_fixture",
    ] {
        assert_eq!(
            count(&c, &format!("SELECT count(*) FROM main.{tbl}")).unwrap(),
            1
        );
    }
    assert_eq!(count(&c, "SELECT count(*) FROM main.sources").unwrap(), 2);
    assert_eq!(fs::read(&p).unwrap(), original_zip);
    let again = preview_fixture(&c, &p);
    assert_eq!(again["match"], "known_playlist_zip");
    assert_eq!(again["noChange"], true);
    assert_eq!(again["toRestore"], 0);
    assert_eq!(again["heldEmptyLists"], 2);
    apply(&mut c, &p, &again);
    assert_eq!(metadata(&c).len(), 2); // Never promote held legacy empties.
}

#[test]
fn all_six_columns_order_multiplicity_and_partition_order_must_match() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("original.zip");
    let q = tmp.path().join("candidate.zip");
    make_zip(&p, &members());
    let mut c = fresh_db();
    import(&mut c, &p);
    legacy(&c);
    let original = items(&c);
    for i in 0..6 {
        let mut m = members();
        match i {
            0 => m[0].1["playlists"][0]["items"][0]["track"]["trackUri"] = json!(B),
            1 => m[0].1["playlists"][0]["items"][0]["track"]["trackName"] = json!("Changed name"),
            2 => {
                m[0].1["playlists"][0]["items"][0]["track"]["artistName"] = json!("Changed artist")
            }
            3 => m[0].1["playlists"][0]["items"][0]["track"]["albumName"] = json!(null),
            4 => m[0].1["playlists"][0]["items"][0]["addedDate"] = json!("2024-02-01"),
            5 => m[0].1["playlists"][0]["items"]
                .as_array_mut()
                .unwrap()
                .swap(0, 1),
            _ => unreachable!(),
        }
        make_zip(&q, &m);
        assert_eq!(preview_err(&c, &q), "data.playlist.itemsMismatch");
        assert_eq!(items(&c), original);
        assert!(!table(&c, "playlist_lists").unwrap());
    }
    let mut m = members();
    m[0].1["playlists"][0]["items"]
        .as_array_mut()
        .unwrap()
        .pop();
    make_zip(&q, &m);
    assert_eq!(preview_err(&c, &q), "data.playlist.itemsMismatch");
}

#[test]
fn partition_reorder_and_same_count_multiplicity_changes_fail() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("original.zip");
    let q = tmp.path().join("candidate.zip");
    let mut m = members();
    m[1].1["playlists"][0]["items"][0] = track(B, "Anonymous B", "2024-01-02");
    make_zip(&p, &m);
    let mut c = fresh_db();
    import(&mut c, &p);
    legacy(&c);
    let original = items(&c);
    m.swap(0, 1);
    make_zip(&q, &m);
    assert_eq!(preview_err(&c, &q), "data.playlist.itemsMismatch");
    m.swap(0, 1);
    m[0].1["playlists"][0]["items"][2] = track(B, "Anonymous B", "2024-01-02");
    make_zip(&q, &m);
    assert_eq!(preview_err(&c, &q), "data.playlist.itemsMismatch");
    assert_eq!(items(&c), original);
    assert!(!table(&c, "playlist_lists").unwrap());
}

#[test]
fn legacy_name_only_difference_is_not_original_proof_and_known_origin_is_strict() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("original.zip");
    let q = tmp.path().join("different-name.zip");
    make_zip(&p, &members());
    let mut m = members();
    m[0].1["playlists"][0]["name"] = json!("Candidate Only");
    make_zip(&q, &m);
    let mut c = fresh_db();
    import(&mut c, &p);
    legacy(&c);
    let a = preview_fixture(&c, &p);
    let b = preview_fixture(&c, &q);
    // Without a known origin there is no way to distinguish a renamed list
    // with the same normalized content; present only counts and require the
    // user's explicit source confirmation, never auto-apply either preview.
    assert_eq!(b["match"], "normalized_items");
    assert_eq!(b["knownAccountReceipt"], false);
    assert_eq!(b["accountVerified"], false);
    assert_ne!(a["normalizedFingerprint"], b["normalizedFingerprint"]);
    assert!(!b.to_string().contains("Candidate Only"));
    assert!(!table(&c, "playlist_lists").unwrap());
    assert_eq!(
        commit(&mut c, &q, &a, &mut |_, _, _| {}, &AtomicBool::new(false)).unwrap_err(),
        "data.playlist.previewChanged"
    );
    apply(&mut c, &p, &a);
    assert_eq!(preview_err(&c, &q), "data.playlist.zipMismatch");
}

#[test]
fn existing_metadata_conflict_and_stale_generation_do_not_overwrite() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("original.zip");
    make_zip(&p, &members());
    let mut c = fresh_db();
    import(&mut c, &p);
    legacy(&c);
    init(&c).unwrap();
    c.execute("INSERT INTO playlist_lists VALUES(1,NULL,?1)", [P])
        .unwrap();
    assert_eq!(preview_err(&c, &p), "data.playlist.metadataMismatch");
    assert_eq!(metadata(&c), vec![(1, None, Some(P.into()))]);
    c.execute(
        "UPDATE playlist_lists SET name='匿名 🎧' WHERE list_id=1",
        [],
    )
    .unwrap();
    let r = preview_fixture(&c, &p);
    assert_eq!(r["alreadyKnown"], 1);
    assert_eq!(r["toRestore"], 1);
    // Change rowids but keep the exact ordered normalized values. The DB
    // generation is different, so a previously issued plan is stale.
    c.execute("UPDATE playlist_items SET rowid=rowid+1000", [])
        .unwrap();
    assert_eq!(
        commit(&mut c, &p, &r, &mut |_, _, _| {}, &AtomicBool::new(false)).unwrap_err(),
        "data.playlist.previewChanged"
    );
    assert_eq!(metadata(&c).len(), 1);
    let r = preview_fixture(&c, &p);
    apply(&mut c, &p, &r);
    assert_eq!(metadata(&c).len(), 2);
}

#[test]
fn cancel_during_archive_and_after_insert_preserves_even_legacy_schema() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("original.zip");
    make_zip(&p, &members());
    let mut c = fresh_db();
    import(&mut c, &p);
    legacy(&c);
    let original = items(&c);
    let cancel = AtomicBool::new(false);
    let mut seen = false;
    let mut progress = |done: u64, total: u64, label: &str| {
        if label == "ZIPを読み込み中" && done > 0 && done < total {
            seen = true;
            cancel.store(true, Ordering::Release);
        }
    };
    assert!(preview(&c, &p, &mut progress, &cancel).is_err());
    assert!(seen);
    assert!(!table(&c, "playlist_lists").unwrap());
    assert_eq!(items(&c), original);
    cancel.store(false, Ordering::Release);
    let expected = preview_fixture(&c, &p);
    let mut applied = false;
    let mut final_seen = false;
    let mut progress = |_: u64, _: u64, label: &str| {
        if label == "プレイリスト名を保存しています…" {
            applied = true;
        }
        if label == "保存を確定しています…" {
            final_seen = true;
            cancel.store(true, Ordering::Release);
        }
    };
    assert!(commit(&mut c, &p, &expected, &mut progress, &cancel).is_err());
    assert!(applied && final_seen);
    assert!(!table(&c, "playlist_lists").unwrap());
    assert!(!table(&c, "playlist_origin").unwrap());
    assert_eq!(count(&c,"SELECT count(*) FROM main.sqlite_master WHERE type='index' AND name='playlist_list_id'").unwrap(),0);
    assert_eq!(items(&c), original);
    apply(&mut c, &p, &expected);
    assert_eq!(metadata(&c).len(), 2);
}

#[test]
fn failed_origin_insert_rolls_back_metadata_and_allows_retry() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("original.zip");
    make_zip(&p, &members());
    let mut c = fresh_db();
    import(&mut c, &p);
    legacy(&c);
    init(&c).unwrap();
    c.execute_batch(
        "CREATE TRIGGER fixture_fail_origin BEFORE INSERT ON playlist_origin
       BEGIN SELECT RAISE(ABORT,'fixture'); END;",
    )
    .unwrap();
    let r = preview_fixture(&c, &p);
    assert!(commit(&mut c, &p, &r, &mut |_, _, _| {}, &AtomicBool::new(false)).is_err());
    assert_eq!(metadata(&c).len(), 0);
    assert_eq!(
        count(&c, "SELECT count(*) FROM playlist_origin").unwrap(),
        0
    );
    c.execute_batch("DROP TRIGGER fixture_fail_origin").unwrap();
    apply(&mut c, &p, &r);
    assert_eq!(metadata(&c).len(), 2);
}

#[test]
fn no_evidence_wrong_type_malformed_or_no_playlist_never_writes() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("original.zip");
    let empty = tmp.path().join("empty.zip");
    let tech = tmp.path().join("tech.zip");
    let nofile = tmp.path().join("nofile.zip");
    let bad = tmp.path().join("bad.zip");
    make_zip(&p, &members());
    make_zip(
        &empty,
        &[(
            "Playlist1.json",
            json!({"playlists":[{"name":"Anonymous empty","items":[]}]}),
        )],
    );
    make_zip(&tech, &[("AudioFileSelection.json", json!([]))]);
    make_zip(&nofile, &[("YourLibrary.json", json!({"tracks":[]}))]);
    let mut c = fresh_db();
    assert_eq!(preview_err(&c, &p), "data.playlist.notImported");
    assert_eq!(preview_err(&c, &tech), "data.playlist.wrongType");
    import(&mut c, &empty);
    let fresh_empty = preview_fixture(&c, &empty);
    assert_eq!(fresh_empty["emptyLists"], 1);
    assert_eq!(fresh_empty["alreadyKnown"], 1);
    assert_eq!(fresh_empty["noChange"], true);
    legacy(&c);
    assert_eq!(preview_err(&c, &empty), "data.playlist.noEvidence");
    let mut c = fresh_db();
    import(&mut c, &p);
    legacy(&c);
    assert_eq!(preview_err(&c, &nofile), "data.playlist.noPlaylistFile");
    let original = items(&c);
    for files in [
        vec![("Playlist1.json", "not-json")],
        vec![
            ("Playlist1.json", "{\"playlists\":[]}"),
            ("extra.json", "invalid"),
        ],
        vec![
            ("Playlist1.json", "{\"playlists\":[]}"),
            ("../escape.json", "{}"),
        ],
        vec![
            ("Playlist1.json", "{\"playlists\":[]}"),
            ("endsong_0.json", "[]"),
        ],
    ] {
        make_raw_zip(&bad, &files);
        assert!(preview(&c, &bad, &mut |_, _, _| {}, &AtomicBool::new(false)).is_err());
        assert!(!table(&c, "playlist_lists").unwrap());
        assert_eq!(items(&c), original);
    }
}
