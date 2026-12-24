use super::*;
use std::{fs, io::Write as _, sync::atomic::AtomicU64};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};
static SEQ: AtomicU64 = AtomicU64::new(0);
struct Z(PathBuf);
impl Z {
    fn new(entries: &[(&str, &str)]) -> Self {
        let path = std::env::temp_dir().join(format!(
            "atlas-next-ingest-test-{}-{}.zip",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        let mut z = ZipWriter::new(f);
        let opt = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for &(p, body) in entries {
            z.start_file(p, opt).unwrap();
            z.write_all(body.as_bytes()).unwrap()
        }
        z.finish().unwrap();
        Self(path)
    }
}
impl Drop for Z {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
fn run(c: &mut Connection, z: &[&Z]) -> R<Value> {
    import(
        c,
        &z.iter().map(|x| x.0.clone()).collect::<Vec<_>>(),
        &mut |_, _, _| {},
        &AtomicBool::new(false),
    )
}
fn conn() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    init(&c).unwrap();
    c
}
const EXT: &str = r#"[{"ts":"2025-12-31T15:15:30Z","ms_played":0,"master_metadata_track_name":"Twin","master_metadata_album_artist_name":"Artist","spotify_track_uri":"spotify:track:AAAAAAAAAAAAAAAAAAAAAA","platform":"Android secret-device","ip_addr":"SENSITIVE_IP","username":"SENSITIVE_NAME","reason_end":"SENSITIVE_REASON"},{"ts":"2026-01-01T00:00:00Z","ms_played":null,"master_metadata_track_name":"Twin","spotify_track_uri":"spotify:track:BBBBBBBBBBBBBBBBBBBBBB"}]"#;
const ACC: &str =
    r#"[{"endTime":"2026-01-01 00:00","msPlayed":10,"trackName":"Twin","artistName":"Artist"}]"#;
#[test]
fn incremental_primary_identity_and_utc() {
    let mut c = conn();
    let a = Z::new(&[("StreamingHistory_music_0.json", ACC)]);
    let e = Z::new(&[
        (
            "Spotify Extended Streaming History/Streaming_History_Audio_2025_0.json",
            EXT,
        ),
        (
            "Spotify Extended Streaming History/Streaming_History_Audio_2026_0.json",
            "[]",
        ),
    ]);
    let a0 = fs::read(&a.0).unwrap();
    assert_eq!(run(&mut c, &[&a]).unwrap()["historyRows"], 1);
    let r = run(&mut c, &[&e]).unwrap();
    assert_eq!(r["historyRows"], 2);
    assert_eq!(r["primarySource"], "extended");
    let row:(i64,i64,i64,i64,String,String)=c.query_row("SELECT COUNT(*),COUNT(ms),COUNT(DISTINCT uri),SUM(ms),min(platform),min(reason_end) FROM history",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).unwrap();
    assert_eq!(row, (2, 1, 2, 0, "android".into(), "other".into()));
    assert_eq!(
        c.query_row(
            "SELECT date(ts,'unixepoch','+9 hours') FROM history WHERE ms=0",
            [],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        "2026-01-01"
    );
    assert_eq!(fs::read(&a.0).unwrap(), a0);
    assert!(run(&mut c, &[&e]).is_err());
    assert_eq!(
        c.query_row("SELECT COUNT(*) FROM plays", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        3
    );
}
#[test]
fn empty_extended_falls_back_without_reinterpreting_missing() {
    let a = Z::new(&[("StreamingHistory_music_0.json", ACC)]);
    let e = Z::new(&[("endsong_0.json", "[]")]);
    let mut c = conn();
    let r = run(&mut c, &[&e, &a]).unwrap();
    assert_eq!(r["primarySource"], "account");
    assert_eq!(r["historyRows"], 1);
}
#[test]
fn invalid_or_duplicate_batch_is_atomic() {
    let mut c = conn();
    let a = Z::new(&[("StreamingHistory_music_0.json", ACC)]);
    let b = Z::new(&[("StreamingHistory_music_1.json", "[]")]);
    assert!(run(&mut c, &[&a, &b]).is_err());
    let e = Z::new(&[("endsong_0.json", EXT), ("endsong_1.json", "[{}]")]);
    assert!(run(&mut c, &[&a, &e]).is_err());
    assert_eq!(
        c.query_row("SELECT COUNT(*) FROM plays", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
    run(&mut c, &[&a]).unwrap();
    let t = Z::new(&[("AudioResolve.json", "[]"), ("other.json", "not-json")]);
    assert!(run(&mut c, &[&t]).is_err());
    assert_eq!(
        c.query_row("SELECT COUNT(*) FROM sources", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    let u = Z::new(&[("misc.json", "[]")]);
    assert!(run(&mut c, &[&u]).is_err());
    let mixed = Z::new(&[
        ("PlaybackRetry.json", "[]"),
        ("YourLibrary.json", r#"{"tracks":[]}"#),
    ]);
    assert!(run(&mut c, &[&mixed]).is_err());
}
#[test]
fn cancel_before_commit_preserves_previous_profile() {
    let mut c = conn();
    let a = Z::new(&[("StreamingHistory_music_0.json", ACC)]);
    run(&mut c, &[&a]).unwrap();
    let e = Z::new(&[("endsong_0.json", EXT)]);
    let f = AtomicBool::new(false);
    assert!(import(
        &mut c,
        &[e.0.clone()],
        &mut |_, _, label| if label == "保存を確定中" {
            f.store(true, Ordering::Release)
        },
        &f
    )
    .is_err());
    assert_eq!(
        c.query_row("SELECT COUNT(*) FROM sources", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        c.query_row("SELECT COUNT(*) FROM history", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
}
#[test]
fn separate_profiles_and_mixed_media() {
    let mut c = conn();
    let c2 = conn();
    let e = Z::new(&[
        (
            "Streaming_History_Audio_2026.json",
            r#"[{"ts":"2026-01-01T00:00:00Z","episode_name":"Spoken"},{"ts":"2026-01-01T00:00:01Z","audiobook_title":"Read"},{"ts":"2026-01-01T00:00:02Z"}]"#,
        ),
        (
            "Streaming_History_Video_2026.json",
            r#"[{"ts":"2026-01-01T00:00:03Z","master_metadata_track_name":"Clip"}]"#,
        ),
    ]);
    run(&mut c, &[&e]).unwrap();
    assert_eq!(
        c.query_row("SELECT count(DISTINCT media) FROM history", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        4
    );
    assert_eq!(
        c2.query_row("SELECT count(*) FROM history", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
}
#[test]
fn technical_dict_markers_sanitization_and_observation_zero() {
    let mut c = conn();
    let t = Z::new(&[
        (
            "AudioFileSelection.json",
            r#"[{"timestamp_utc":"2025-01-01T00:00:00.000Z","message_bitrate":96000,"message_target_bitrate":160000,"message_file_origin":"SENSITIVE_NAME"},{"timestamp_utc":"2025-01-01T00:00:00.000Z"}]"#,
        ),
        (
            "Download.json",
            r#"[{"timestamp_utc":"2025-01-01T00:00:00Z","message_bytes_from_cache":0,"context_device_model":"SENSITIVE_DEVICE"}]"#,
        ),
        (
            "AudioRouteSegmentEnd.json",
            r#"[{"timestamp_utc":"2025-01-01T00:00:00Z","message_current_route_type":"SENSITIVE_DEVICE","message_current_route_name":"SENSITIVE_NAME"}]"#,
        ),
        (
            "ReleaseRadarServedRecs.json",
            r#"[{"timestamp_utc":"2025-01-01T00:00:00Z","message_track_uris":["spotify:track:CCCCCCCCCCCCCCCCCCCCCC","spotify:user:SENSITIVE_NAME","https://invalid/evil"]}]"#,
        ),
    ]);
    let r = run(&mut c, &[&t]).unwrap();
    assert_eq!(r["primarySource"], Value::Null);
    assert_eq!(r["recommendationSlots"], 1);
    assert_eq!(r["historyRows"], 0);
    assert_eq!(
        c.query_row(
            "SELECT count(DISTINCT event_id) FROM tech WHERE metric='event'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        4
    );
    assert_eq!(
        c.query_row(
            "SELECT COUNT(*) FROM tech WHERE metric='cache_bytes' AND value=0",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
    assert_eq!(
        c.query_row(
            "SELECT COUNT(*) FROM tech WHERE category='other'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
    assert_eq!(c.query_row("SELECT COUNT(*) FROM tech WHERE instr(coalesce(uri,'')||coalesce(category,''),'SENSITIVE')>0",[],|r|r.get::<_,i64>(0)).unwrap(),0);
}
#[test]
fn auxiliary_fields_and_canonical_identifiers() {
    let mut c = conn();
    let a = Z::new(&[
        (
            "YourLibrary.json",
            r#"{"tracks":[{"track":"A","artist":"B","uri":"spotify:track:DDDDDDDDDDDDDDDDDDDDDD"}],"other":["SENSITIVE_NAME"]}"#,
        ),
        (
            "Playlist1.json",
            r#"{"playlists":[{"name":"SENSITIVE_NAME","items":[{"track":{"trackName":"A","trackUri":"spotify:track:DDDDDDDDDDDDDDDDDDDDDD"},"addedDate":"2025-01-01"}]}]}"#,
        ),
        (
            "Wrapped2025.json",
            r#"{"yearlyMetrics":{"totalMsListened":0},"topTracks":{"topTracks":[{"trackUri":"spotify:track:DDDDDDDDDDDDDDDDDDDDDD","count":2,"msPlayed":100}]}}"#,
        ),
    ]);
    let r = run(&mut c, &[&a]).unwrap();
    assert_eq!(r["savedItems"], 1);
    assert_eq!(r["playlistItems"], 1);
    assert_eq!(r["wrappedRows"], 3);
    assert_eq!(
        c.query_row(
            "SELECT count(*) FROM wrapped WHERE year=2025 AND metric='total_ms' AND value=0",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
}

#[test]
fn archive_central_audit_detects_duplicate_names_and_nonregular_members() {
    let z = Z::new(&[("endsong_0.json", "[]"), ("endsong_1.json", "[]")]);
    let b = fs::read(&z.0).unwrap();
    let mut dup = b.clone();
    let find = b"endsong_1.json";
    for i in 0..=dup.len() - find.len() {
        if &dup[i..i + find.len()] == find {
            dup[i + 8] = b'0'
        }
    }
    fs::write(&z.0, dup).unwrap();
    let mut c = conn();
    assert!(run(&mut c, &[&z]).is_err());
    let mut nonregular = b;
    let i = nonregular
        .windows(4)
        .position(|b| b == b"PK\x01\x02")
        .unwrap();
    nonregular[i + 38..i + 42].copy_from_slice(&(0xa000u32 << 16).to_le_bytes());
    fs::write(&z.0, nonregular).unwrap();
    assert!(run(&mut c, &[&z]).is_err());
    assert_eq!(
        c.query_row("SELECT count(*) FROM sources", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
}
#[test]
fn bad_duration_and_technical_metrics() {
    for bad_ms in ["-1", "1.1", "9223372036854775807", "\"1\""] {
        let data = format!(r#"[{{"ts":"2025-01-01T00:00:00Z","ms_played":{bad_ms}}}]"#);
        let z = Z::new(&[("endsong_0.json", &data)]);
        assert!(run(&mut conn(), &[&z]).is_err());
    }
    let z = Z::new(&[
        (
            "AudioStreamingSettingsReport.json",
            r#"[{"timestamp_utc":"2026-01-01T00:00:00Z","message_play_bitrate_wifi":160000,"message_user_selected_play_bitrate_wifi":0,"message_user_selected_play_bitrate_cellular":-1}]"#,
        ),
        (
            "ConnectionInfo.json",
            r#"[{"timestamp_utc":"2026-01-01T00:00:00Z","message_reachability_type":"wlan"}]"#,
        ),
        (
            "ConnectTransferResult.json",
            r#"[{"timestamp_utc":"2026-01-01T00:00:00Z","message_result":"failure","message_duration":0}]"#,
        ),
        (
            "RawCoreStream.json",
            r#"[{"timestamp_utc":"2026-01-01T00:00:00Z","message_content_uri":"spotify:track:EEEEEEEEEEEEEEEEEEEEEE","message_ms_played":0}]"#,
        ),
    ]);
    let mut c = conn();
    let r = run(&mut c, &[&z]).unwrap();
    assert_eq!(r["technicalObservations"], 4);
    assert_eq!(r["historyRows"], 0);
    let n = |s: &str| c.query_row(s, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(
        n("SELECT count(*) FROM tech WHERE category IN ('automatic','unset','wifi','failure')"),
        4
    );
    assert_eq!(n("SELECT count(*) FROM tech WHERE metric='selected_wifi_bps' OR metric='selected_cellular_bps'"),0);
    assert_eq!(n("SELECT count(*) FROM tech WHERE metric IN ('transfer_ms','core_played_ms') AND value=0"),2);
}
