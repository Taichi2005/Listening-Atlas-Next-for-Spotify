use super::*;
use chrono::{DateTime, Utc};
use rusqlite::OpenFlags;
use std::{fs, io::Write};
use std::sync::atomic::Ordering;
use tempfile::TempDir;
use zip::write::SimpleFileOptions;

const A: &str = "spotify:track:AAAAAAAAAAAAAAAAAAAAAA";
const B: &str = "spotify:track:BBBBBBBBBBBBBBBBBBBBBB";
const C: &str = "spotify:track:CCCCCCCCCCCCCCCCCCCCCC";
const D: &str = "spotify:track:DDDDDDDDDDDDDDDDDDDDDD";
fn ext(t: &str, u: Option<&str>, ms: Option<i64>) -> Value {
    json!({"ts":t,"spotify_track_uri":u,"ms_played":ms,
        "master_metadata_track_name":"Anonymous Twin","master_metadata_album_artist_name":"Anonymous",
        "ip_addr":"TEST_PRIVATE_IP","username":"TEST_PRIVATE_NAME",
        "platform":"Android TEST_PRIVATE_DEVICE"})
}
fn account(t: &str, u: Option<&str>, ms: Option<i64>) -> Value {
    json!({"endTime":t,"trackUri":u,"msPlayed":ms,"trackName":"Anonymous Twin","artistName":"Anonymous"})
}
fn zip(path: &Path, members: &[(&str, Value)]) {
    let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for (n, v) in members {
        z.start_file(*n, SimpleFileOptions::default()).unwrap();
        serde_json::to_writer(&mut z, v).unwrap();
    }
    z.finish().unwrap();
}
fn zip_raw(path: &Path, members: &[(&str, &str)]) {
    let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for (n, v) in members {
        z.start_file(*n, SimpleFileOptions::default()).unwrap();
        z.write_all(v.as_bytes()).unwrap();
    }
    z.finish().unwrap();
}
fn new_db() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    super::super::init(&c).unwrap();
    c
}
fn initial(c: &mut Connection, p: &Path) {
    super::super::import(
        c,
        &[p.to_path_buf()],
        &mut |_, _, _| {},
        &AtomicBool::new(false),
    )
    .unwrap();
}
fn count(c: &Connection, q: &str) -> i64 {
    c.query_row(q, [], |r| r.get(0)).unwrap()
}
fn plan(c: &Connection, p: &Path) -> Value {
    preview(c, p, &AtomicBool::new(false)).unwrap()
}
fn apply(c: &mut Connection, p: &Path, r: &Value) -> Value {
    commit(c, p, r, &AtomicBool::new(false)).unwrap()
}

#[test]
fn exact_initial_zip_is_noop_even_when_account_uri_and_seconds_are_missing() {
    let d = TempDir::new().unwrap();
    let p = d.path().join("one.zip");
    zip(
        &p,
        &[(
            "StreamingHistory_music_0.json",
            json!([
                account("2024-01-01 00:00", None, Some(0)),
                account("2024-01-01 00:00", None, None),
            ]),
        )],
    );
    let original = fs::read(&p).unwrap();
    let mut c = new_db();
    initial(&mut c, &p);
    let r = plan(&c, &p);
    assert_eq!(r["exactZip"], true);
    assert_eq!(r["counts"]["duplicates"], 2);
    assert_eq!(r["counts"]["added"], 0);
    assert_eq!(r["counts"]["ambiguous"], 0);
    assert_eq!(r["counts"]["removed"], 0);
    assert_eq!(r["noChange"], true);
    let before = generation(&c, &AtomicBool::new(false)).unwrap();
    apply(&mut c, &p, &r);
    assert_eq!(generation(&c, &AtomicBool::new(false)).unwrap(), before);
    assert_eq!(
        count(&c, "SELECT count(*) FROM main.history_update_receipts"),
        1
    );
    assert_eq!(count(&c, "SELECT COUNT(*) FROM main.plays WHERE ms=0"), 1);
    assert_eq!(
        count(&c, "SELECT COUNT(*) FROM main.plays WHERE ms IS NULL"),
        1
    );
    assert_eq!(fs::read(&p).unwrap(), original);
}

#[test]
fn strict_multiset_no_cross_source_dedup_conflicts_hold_and_receipt_preserves_them() {
    let d = TempDir::new().unwrap();
    let old = d.path().join("old.zip");
    let ac = d.path().join("account.zip");
    let next = d.path().join("next.zip");
    let repack = d.path().join("repacked.zip");
    let t0 = "2024-01-01T00:00:00Z";
    let t1 = "2024-01-01T00:01:15Z";
    let t2 = "2024-01-01T00:02:22Z";
    let t3 = "2024-01-01T00:03:30Z";
    let oldrows = json!([
        ext(t0, Some(A), Some(10)),
        ext(t0, Some(A), Some(10)),
        ext(t1, Some(B), Some(20)),
        ext(t2, Some(C), None)
    ]);
    zip(&old, &[("Streaming_History_Audio_2024_0.json", oldrows)]);
    zip(
        &ac,
        &[(
            "StreamingHistory_music_0.json",
            json!([
                account("2023-12-31 23:59", None, Some(200)),
                account("2024-01-01 00:00", Some(A), Some(10)),
                account("2024-01-01 00:04", None, Some(99))
            ]),
        )],
    );
    let rows = json!([
        ext(t0, Some(A), Some(10)),
        ext(t0, Some(A), Some(10)),
        ext(t0, Some(A), Some(10)),
        ext(t0, Some(D), Some(10)),
        ext(t1, Some(B), Some(21)),
        ext(t2, Some(C), None),
        ext("2024-01-01T00:01:30Z", None, Some(5)),
        ext(t3, Some(B), Some(0)),
        ext("2024-01-01T00:03:31Z", None, None)
    ]);
    zip(
        &next,
        &[
            ("Streaming_History_Audio_2024_1.json", rows.clone()),
            (
                "IgnoredExtra.json",
                json!({"ignored":"TEST_PRIVATE_IGNORED"}),
            ),
        ],
    );
    zip(&repack, &[("Streaming_History_Audio_2024_2.json", rows)]);
    let mut c = new_db();
    initial(&mut c, &old);
    initial(&mut c, &ac);
    c.execute_batch("
        CREATE TABLE marks(key TEXT PRIMARY KEY);INSERT INTO marks VALUES('anonymous-mark');
        CREATE TABLE local_art_fixture(v TEXT);INSERT INTO local_art_fixture VALUES('anonymous-image');
        INSERT INTO wrapped(year,metric,value) VALUES(2024,'total_ms',42);
        INSERT INTO saved(uri,kind,title) VALUES('spotify:track:AAAAAAAAAAAAAAAAAAAAAA','track','Anonymous');
        INSERT INTO sources(kind) VALUES('technical');
        INSERT INTO tech(event_id,ts,kind,metric,value) VALUES(101,1704067200,'AudioFileSelection','event',1);
        INSERT INTO recommendations(ts,channel,uri) VALUES(1704067200,'daylist','spotify:track:BBBBBBBBBBBBBBBBBBBBBB');
    ").unwrap();
    let before = generation(&c, &AtomicBool::new(false)).unwrap();
    let r = plan(&c, &next);
    assert_eq!(generation(&c, &AtomicBool::new(false)).unwrap(), before);
    assert_eq!(
        r["counts"],
        json!({"incoming":9,"existing":4,"added":4,"duplicates":2,"ambiguous":3,"rejected":0,"oldOnly":2,"removed":0})
    );
    assert_eq!(r["oldCoverage"]["rows"], 4);
    assert_eq!(r["resultCoverage"]["rows"], 8);
    assert_eq!(r["retainedOutsideIncoming"]["before"]["rows"],0);
    assert_eq!(r["retainedOutsideIncoming"]["after"]["rows"],0);
    assert_eq!(r["primarySource"], "extended");
    assert_eq!(r["outsidePrimary"]["oldRows"], 2);
    assert_eq!(r["outsidePrimary"]["resultRows"], 2);
    assert_eq!(r["accountRowsKeptSeparate"], 3);
    assert_eq!(r["ignoredMembers"], 1);
    assert_eq!(r["accountVerified"], false);
    assert_eq!(count(&c, "SELECT count(*) FROM main.plays"), 7);
    apply(&mut c, &next, &r);
    assert_eq!(count(&c, "SELECT count(*) FROM main.history"), 8);
    assert_eq!(
        count(&c, "SELECT count(*) FROM main.plays WHERE source='account'"),
        3
    );
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM main.history WHERE uri='spotify:track:AAAAAAAAAAAAAAAAAAAAAA'"
        ),
        3
    );
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM main.history WHERE uri='spotify:track:DDDDDDDDDDDDDDDDDDDDDD'"
        ),
        1
    );
    assert_eq!(
        count(&c, "SELECT count(*) FROM main.history WHERE ms=21"),
        0
    );
    assert_eq!(count(&c, "SELECT count(*) FROM main.history WHERE ms=0"), 1);
    assert_eq!(
        count(&c, "SELECT count(*) FROM main.history WHERE ms IS NULL"),
        2
    );
    for table in [
        "marks",
        "local_art_fixture",
        "wrapped",
        "saved",
        "tech",
        "recommendations",
    ] {
        assert_eq!(count(&c, &format!("SELECT count(*) FROM main.{table}")), 1);
    }
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM main.plays WHERE platform LIKE '%TEST_PRIVATE%'"
        ),
        0
    );
    let again = plan(&c, &next);
    assert_eq!(again["exactZip"], true);
    assert_eq!(again["counts"]["duplicates"], 6);
    assert_eq!(again["counts"]["ambiguous"], 3);
    assert_eq!(again["counts"]["added"], 0);
    apply(&mut c, &next, &again);
    let different_zip = plan(&c, &repack);
    assert_eq!(different_zip["exactZip"], false);
    assert_eq!(different_zip["counts"]["added"], 0);
    assert_eq!(count(&c, "SELECT count(*) FROM main.history"), 8);
}

#[test]
fn account_minute_overlap_is_held_and_known_precise_multiplicity_is_preserved() {
    let d = TempDir::new().unwrap();
    let old = d.path().join("old.zip");
    let next = d.path().join("next.zip");
    zip(
        &old,
        &[(
            "StreamingHistory_music_0.json",
            json!([
                account("2024-01-01 00:00", None, Some(10)),
                account("2024-01-01 00:02:12", Some(B), Some(20)),
                account("2024-01-01 00:04", None, Some(30))
            ]),
        )],
    );
    zip(
        &next,
        &[
            (
                "StreamingHistory_music_2.json",
                json!([
                    account("2024-01-01 00:00", None, Some(10)),
                    account("2024-01-01 00:00:50", Some(C), Some(20)),
                    account("2024-01-01 00:02:12", Some(B), Some(20)),
                    account("2024-01-01 00:02:12", Some(B), Some(20)),
                    account("2024-01-01 00:03", None, Some(13)),
                    account("2024-01-01 00:04:59", Some(A), Some(15)),
                    account("2024-01-01 00:05", None, Some(30))
                ]),
            ),
            (
                "YourLibrary.json",
                json!({"tracks":[{"uri":A,"track":"Not imported"}]}),
            ),
        ],
    );
    let mut c = new_db();
    initial(&mut c, &old);
    let r = plan(&c, &next);
    assert_eq!(r["counts"]["duplicates"], 1);
    assert_eq!(r["counts"]["ambiguous"], 4);
    assert_eq!(r["counts"]["added"], 2);
    assert_eq!(r["ignoredMembers"], 1);
    apply(&mut c, &next, &r);
    assert_eq!(count(&c, "SELECT count(*) FROM main.plays"), 5);
    assert_eq!(count(&c, "SELECT count(*) FROM main.saved"), 0);
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM main.plays WHERE uri='spotify:track:BBBBBBBBBBBBBBBBBBBBBB'"
        ),
        2
    );
}

#[test]
fn timestamp_precision_is_not_invented_and_missing_legacy_schema_is_readonly() {
    let d = TempDir::new().unwrap();
    let db = d.path().join("legacy.sqlite3");
    let p = d.path().join("new.zip");
    zip(
        &p,
        &[(
            "endsong_1.json",
            json!([
                ext("2024-01-01T00:00:00.123Z", Some(A), Some(10)),
                ext("2024-01-01T00:00:01Z", Some(B), Some(20)),
                ext("2024-01-01T00:01:00.250Z", Some(C), Some(30))
            ]),
        )],
    );
    {
        let c = Connection::open(&db).unwrap();
        super::super::init(&c).unwrap();
        c.execute_batch(
            "INSERT INTO sources VALUES('extended');
          INSERT INTO plays(source,ts,ms,media,uri,title) VALUES
          ('extended',1704067200,10,'music','spotify:track:AAAAAAAAAAAAAAAAAAAAAA','Anonymous'),
          ('extended',1704067201,20,'music','spotify:track:BBBBBBBBBBBBBBBBBBBBBB','Anonymous');
          DROP TABLE main.history_update_receipts;DROP TABLE main.history_update_precision;",
        )
        .unwrap();
    }
    let ro = Connection::open_with_flags(&db, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let original = fs::read(&db).unwrap();
    let r = plan(&ro, &p);
    assert_eq!(r["legacyPrecisionRows"], 2);
    assert_eq!(r["counts"]["duplicates"], 1);
    assert_eq!(r["counts"]["ambiguous"], 1);
    assert_eq!(r["counts"]["added"], 1);
    assert!(!has_table(&ro, "history_update_receipts").unwrap());
    assert!(!has_table(&ro, "history_update_precision").unwrap());
    assert_eq!(count(&ro, "SELECT count(*) FROM main.plays"), 2);
    drop(ro);
    assert_eq!(fs::read(&db).unwrap(), original);
    let mut c = Connection::open(&db).unwrap();
    apply(&mut c, &p, &r);
    assert_eq!(count(&c, "SELECT count(*) FROM main.plays"), 3);
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM main.history_update_precision WHERE exact_second=0"
        ),
        1
    );
    let next = d.path().join("new-precise.zip");
    zip(
        &next,
        &[(
            "endsong_2.json",
            json!([ext("2024-01-01T00:01:00Z", Some(C), Some(30))]),
        )],
    );
    let r = plan(&c, &next);
    assert_eq!(r["counts"]["ambiguous"], 1);
    assert_eq!(r["counts"]["duplicates"], 0);
    assert_eq!(r["counts"]["added"], 0);
}

#[test]
fn cancel_during_member_read_and_after_main_inserts_rolls_back_everything() {
    let d=TempDir::new().unwrap();
    let p=d.path().join("base.zip");
    let update=d.path().join("update.zip");
    zip(&p,&[("endsong_0.json",json!([ext("2024-01-01T00:00:00Z",Some(A),Some(10))]))]);
    zip(&update,&[
        ("endsong_1.json",json!([ext("2024-01-01T00:01:00Z",Some(B),Some(20))])),
        ("endsong_2.json",json!([ext("2024-01-01T00:02:00Z",Some(C),Some(30))])),
    ]);
    let mut c=new_db();
    initial(&mut c,&p);
    let pristine=generation(&c,&AtomicBool::new(false)).unwrap();
    let cancel=AtomicBool::new(false);
    let mut read_seen=false;
    let mut progress=|done:u64,total:u64,label:&str| {
        if label=="ZIPを読み込み中"&&done>0&&done<total {
            read_seen=true;
            cancel.store(true,Ordering::Release);
        }
    };
    assert!(preview_progress(&c,&update,&mut progress,&cancel).is_err());
    assert!(read_seen);
    assert_eq!(generation(&c,&AtomicBool::new(false)).unwrap(),pristine);
    let expected=plan(&c,&update);
    assert_eq!(expected["retainedOutsideIncoming"]["before"]["rows"],1);
    cancel.store(false,Ordering::Release);
    let mut apply_seen=false;
    let mut final_seen=false;
    let mut progress=|_:u64,_:u64,label:&str| {
        if label=="履歴の差分を保存しています…" {apply_seen=true;}
        if label=="保存を確定しています…" {
            final_seen=true;
            cancel.store(true,Ordering::Release);
        }
    };
    assert!(commit_progress(&mut c,&update,&expected,&mut progress,&cancel).is_err());
    assert!(apply_seen && final_seen);
    assert_eq!(generation(&c,&AtomicBool::new(false)).unwrap(),pristine);
    assert_eq!(count(&c,"SELECT count(*) FROM main.plays"),1);
    assert_eq!(count(&c,"SELECT count(*) FROM main.history_update_receipts"),1);
    assert_eq!(count(&c,"SELECT count(*) FROM main.history_update_precision"),1);
    // After cancelling after the INSERTs, the exact same confirmed snapshot
    // remains valid and the connection has no leftover TEMP objects.
    apply(&mut c,&update,&expected);
    assert_eq!(count(&c,"SELECT count(*) FROM main.plays"),3);
}

#[test]
fn stale_preview_invalid_archive_cancel_and_rollback_keep_old_profile() {
    let d = TempDir::new().unwrap();
    let old = d.path().join("old.zip");
    let next = d.path().join("new.zip");
    zip(
        &old,
        &[(
            "endsong_0.json",
            json!([ext("2024-01-01T00:00:00Z", Some(A), Some(10))]),
        )],
    );
    let rows = json!([ext("2024-01-01T00:05:30Z", Some(B), Some(20))]);
    zip(&next, &[("endsong_1.json", rows.clone())]);
    let mut c = new_db();
    initial(&mut c, &old);
    let first = plan(&c, &next);
    c.execute("UPDATE main.plays SET title='Other anonymous label'", [])
        .unwrap();
    assert_eq!(
        commit(&mut c, &next, &first, &AtomicBool::new(false)).unwrap_err(),
        "data.import.historyPreviewChanged"
    );
    assert_eq!(count(&c, "SELECT count(*) FROM main.plays"), 1);
    let second = plan(&c, &next);
    zip(
        &next,
        &[("endsong_1.json", rows.clone()), ("extra.json", json!({}))],
    );
    assert_eq!(
        commit(&mut c, &next, &second, &AtomicBool::new(false)).unwrap_err(),
        "data.import.historyPreviewChanged"
    );
    let third = plan(&c, &next);
    assert!(commit(&mut c, &next, &third, &AtomicBool::new(true)).is_err());
    assert!(preview(&c, &next, &AtomicBool::new(true)).is_err());
    c.execute_batch(
        "CREATE TRIGGER fixture_receipt_failure BEFORE INSERT ON history_update_receipts
        BEGIN SELECT RAISE(ABORT,'fixture'); END;",
    )
    .unwrap();
    assert!(commit(&mut c, &next, &third, &AtomicBool::new(false)).is_err());
    assert_eq!(count(&c, "SELECT count(*) FROM main.plays"), 1);
    assert_eq!(
        count(&c, "SELECT count(*) FROM main.history_update_receipts"),
        1
    );
    assert_eq!(
        count(&c, "SELECT count(*) FROM main.history_update_precision"),
        1
    );
    c.execute_batch("DROP TRIGGER fixture_receipt_failure")
        .unwrap();
    apply(&mut c, &next, &third);
    assert_eq!(count(&c, "SELECT count(*) FROM main.plays"), 2);
    // The same connection must be usable immediately after failure/rollback.
    for entries in [
        vec![("endsong_1.json", "[{}]")],
        vec![("endsong_1.json", "[]"), ("unknown.json", "invalid")],
        vec![("endsong_1.json", "[]"), ("../escape.json", "[]")],
        vec![
            ("endsong_1.json", "[]"),
            ("StreamingHistory_music_0.json", "[]"),
        ],
    ] {
        let bad = d.path().join("bad.zip");
        zip_raw(&bad, &entries);
        assert!(preview(&c, &bad, &AtomicBool::new(false)).is_err());
        assert_eq!(count(&c, "SELECT count(*) FROM main.plays"), 2);
    }
}

#[test]
fn wrong_type_missing_source_empty_archive_and_primary_switch() {
    let d = TempDir::new().unwrap();
    let ac = d.path().join("account.zip");
    let old = d.path().join("empty-extended.zip");
    let next = d.path().join("extended.zip");
    let tech = d.path().join("tech.zip");
    let nohist = d.path().join("nohistory.zip");
    zip(
        &ac,
        &[(
            "StreamingHistory_music_0.json",
            json!([account("2024-01-01 00:00", None, Some(10))]),
        )],
    );
    zip(&old, &[("endsong_0.json", json!([]))]);
    zip(
        &next,
        &[(
            "endsong_1.json",
            json!([ext("2024-01-01T00:01:00Z", Some(A), Some(20))]),
        )],
    );
    zip(&tech, &[("AudioFileSelection.json", json!([]))]);
    zip(&nohist, &[("YourLibrary.json", json!({"tracks":[]}))]);
    let mut c = new_db();
    initial(&mut c, &ac);
    assert_eq!(
        preview(&c, &next, &AtomicBool::new(false)).unwrap_err(),
        "data.import.historyNotImported"
    );
    assert_eq!(
        preview(&c, &tech, &AtomicBool::new(false)).unwrap_err(),
        "data.import.historyWrongType"
    );
    assert_eq!(
        preview(&c, &nohist, &AtomicBool::new(false)).unwrap_err(),
        "data.import.historyNoHistory"
    );
    initial(&mut c, &old);
    let empty = plan(&c, &old);
    assert_eq!(empty["exactZip"], true);
    assert_eq!(empty["incomingCoverage"]["rows"], 0);
    assert_eq!(empty["incomingCoverage"]["firstUtc"], Value::Null);
    let r = plan(&c, &next);
    assert_eq!(r["oldPrimarySource"], "account");
    assert_eq!(r["primarySource"], "extended");
    assert_eq!(r["accountRowsKeptSeparate"], 1);
    assert_eq!(r["outsidePrimary"]["resultRows"], 1);
    apply(&mut c, &next, &r);
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM main.history WHERE source='extended'"
        ),
        1
    );
    assert_eq!(
        count(&c, "SELECT count(*) FROM main.plays WHERE source='account'"),
        1
    );
}

#[test]
#[ignore = "large anonymous 120k-row performance fixture; run explicitly"]
fn large_anonymous_snapshot_preserves_100k_and_adds_20k() {
    let d = TempDir::new().unwrap();
    let p = d.path().join("large.zip");
    let mut c = new_db();
    let base = 1704067200i64;
    {
        let tx = c.transaction().unwrap();
        tx.execute("INSERT INTO sources VALUES('extended')", [])
            .unwrap();
        {
            let mut q=tx.prepare("INSERT INTO plays(source,ts,ms,media,uri,title) VALUES('extended',?1,1000,'music',?2,'Anonymous')").unwrap();
            for i in 0..100_000 {
                q.execute(params![base + i, A]).unwrap();
            }
        }
        tx.commit().unwrap();
    }
    {
        let mut z = zip::ZipWriter::new(fs::File::create(&p).unwrap());
        z.start_file("endsong_1.json", SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"[").unwrap();
        for i in 0..120_000 {
            if i > 0 {
                z.write_all(b",").unwrap();
            }
            let ts: DateTime<Utc> = DateTime::from_timestamp(base + i, 0).unwrap();
            serde_json::to_writer(&mut z, &ext(&ts.to_rfc3339(), Some(A), Some(1000))).unwrap();
        }
        z.write_all(b"]").unwrap();
        z.finish().unwrap();
    }
    let start = std::time::Instant::now();
    let r = plan(&c, &p);
    assert_eq!(r["counts"]["duplicates"], 100_000);
    assert_eq!(r["counts"]["added"], 20_000);
    assert_eq!(r["counts"]["ambiguous"], 0);
    let preview_time = start.elapsed();
    apply(&mut c, &p, &r);
    eprintln!(
        "anonymous 120k fixture: preview {:?}; total {:?}",
        preview_time,
        start.elapsed()
    );
    assert_eq!(count(&c, "SELECT count(*) FROM history"), 120_000);
}
