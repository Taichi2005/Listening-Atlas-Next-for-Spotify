use super::{check, sql, R};
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, Timelike};
use rusqlite::{params, Connection};
use serde::de::{Deserializer as _, Error as _, SeqAccess, Visitor};
use serde::Deserialize;
use serde_json::Value as V;
use std::{fmt, sync::atomic::AtomicBool};
pub(super) struct Input<'a> {
    pub db: &'a Connection,
    pub kind: &'a str,
    pub name: &'a str,
    pub cancel: &'a AtomicBool,
}
fn bad() -> String {
    "JSONの構造・値またはサイズが対象形式に合いません。変更は保存していません。".into()
}
fn stem(n: &str) -> Option<&str> {
    n.strip_suffix(".json")
}
fn numbered(s: &str, prefix: &str) -> bool {
    s.strip_prefix(prefix)
        .is_some_and(|r| !r.is_empty() && r.bytes().all(|x| x.is_ascii_digit()))
}
fn longhist(s: &str) -> bool {
    [
        "Streaming_History_Audio_",
        "Streaming_History_Video_",
        "endsong_",
        "endvideo_",
    ]
    .iter()
    .any(|p| {
        s.strip_prefix(p).is_some_and(|x| {
            !x.is_empty()
                && x.as_bytes()[0].is_ascii_digit()
                && x.bytes()
                    .all(|b| b.is_ascii_digit() || b == b'_' || b == b'-')
        })
    })
}
fn acchist(s: &str) -> bool {
    [
        "StreamingHistory_music_",
        "StreamingHistory_podcast_",
        "StreamingHistory_audiobook_",
        "StreamingHistory",
    ]
    .iter()
    .any(|p| numbered(s, p))
}
pub(super) fn history_file(name: &str) -> bool {
    stem(name).is_some_and(|s| longhist(s) || acchist(s))
}
pub(super) fn playlist_file(name: &str) -> bool {
    stem(name).is_some_and(|s| s == "Playlist" || numbered(s, "Playlist"))
}
fn tech_name(s: &str) -> &str {
    s.rsplit_once('_')
        .filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .map(|x| x.0)
        .unwrap_or(s)
}
const TECH: &[&str] = &[
    "AudioFileSelection",
    "AudioStreamingSettingsReport",
    "Download",
    "AudioRouteSegmentEnd",
    "ConnectionInfo",
    "ConnectTransferResult",
    "AudioResolve",
    "Stutter",
    "PlaybackError",
    "PlaybackRetry",
    "RawCoreStream",
    "ReleaseRadarServedRecs",
    "DaylistGenerated",
    "OnRepeatContents",
    "DJTrackServed",
];
pub(super) fn classify(n: &str) -> Option<&'static str> {
    let s = stem(n)?;
    if longhist(s) {
        Some("extended")
    } else if acchist(s)
        || s == "YourLibrary"
        || numbered(s, "Playlist")
        || s == "Playlist"
        || wrapped_year(s).is_some()
    {
        Some("account")
    } else if TECH.contains(&tech_name(s)) {
        Some("technical")
    } else {
        None
    }
}
pub(super) fn wrapped_year(s: &str) -> Option<i64> {
    let t = s.strip_prefix("Wrapped")?;
    if t.len() != 4 {
        return None;
    }
    t.parse::<i64>().ok().filter(|y| (2000..=2200).contains(y))
}
fn text<'a>(v: &'a V, k: &str) -> Option<&'a str> {
    let s = v.get(k)?.as_str()?.trim();
    (!s.is_empty() && s.len() <= 2048 && !s.chars().any(char::is_control)).then_some(s)
}
fn uri(s: Option<&str>, types: &[&str]) -> Option<String> {
    let s = s?;
    let mut p = s.split(':');
    if p.next()? != "spotify" {
        return None;
    }
    let kind = p.next()?;
    let id = p.next()?;
    if p.next().is_some()
        || !types.contains(&kind)
        || id.len() != 22
        || !id.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        return None;
    }
    Some(s.to_owned())
}
fn ts(s: &str) -> Option<i64> {
    if let Ok(t) = DateTime::parse_from_rfc3339(s) {
        return (1970..=2200).contains(&t.year()).then(|| t.timestamp());
    }
    for fmt in [
        "%Y-%m-%d %H:%M",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M:%S%.f",
    ] {
        if let Ok(t) = NaiveDateTime::parse_from_str(s, fmt) {
            return (1970..=2200)
                .contains(&t.year())
                .then(|| t.and_utc().timestamp());
        }
    }
    None
}
// A source timestamp explicitly expressed to whole seconds can participate in
// strict update identity. Do not infer seconds from an ordinary minute stamp.
// Fractional seconds in the old normalized table are not recoverable.
fn exact_whole_second(s: &str, ext: bool) -> bool {
    if let Ok(t) = DateTime::parse_from_rfc3339(s) {
        return t.nanosecond() == 0;
    }
    !ext && ["%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M:%S%.f"]
        .iter()
        .any(|fmt| NaiveDateTime::parse_from_str(s, fmt).is_ok_and(|t| t.nanosecond()==0))
}
fn date(s: Option<&str>) -> Option<&str> {
    let s = s?;
    let d = NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()?;
    (s.len() == 10 && (1970..=2200).contains(&d.year())).then_some(s)
}
fn ms(v: &V, k: &str) -> R<Option<i64>> {
    match v.get(k) {
        None | Some(V::Null) => Ok(None),
        Some(n) => n
            .as_i64()
            .filter(|x| (0..=31_536_000_000).contains(x))
            .map(Some)
            .ok_or_else(bad),
    }
}
fn flag(v: &V, k: &str) -> Option<bool> {
    v.get(k)?.as_bool()
}
fn plat(v: &V) -> Option<&'static str> {
    platform_category(text(v, "platform")?)
}
fn platform_category(raw: &str) -> Option<&'static str> {
    let raw = raw.to_ascii_lowercase();
    Some(if raw.starts_with("android") {
        "android"
    } else if raw.starts_with("ios") || raw.starts_with("iphone") || raw.starts_with("ipad") {
        "ios"
    } else if raw.starts_with("windows") {
        "windows"
    } else if raw.starts_with("os x") || raw.starts_with("mac") {
        "macos"
    } else if raw.starts_with("linux") {
        "linux"
    } else if raw.contains("web player") || raw.starts_with("web") {
        "web"
    } else {
        "other"
    })
}
fn reason<'a>(v: &'a V, k: &str) -> Option<&'a str> {
    let s = text(v, k)?;
    Some(match s {
        "trackdone"
        | "fwdbtn"
        | "backbtn"
        | "endplay"
        | "playbtn"
        | "appload"
        | "clickrow"
        | "remote"
        | "trackerror"
        | "logout"
        | "popup"
        | "unexpected-exit"
        | "unexpected-exit-while-paused"
        | "unknown" => s,
        _ => "other",
    })
}
fn play(cx: &Input, v: &V, staging_update: bool) -> R<()> {
    let ext = cx.kind == "extended";
    let timestamp = text(v, if ext { "ts" } else { "endTime" }).ok_or_else(bad)?;
    let tt = ts(timestamp).ok_or_else(bad)?;
    let exact = exact_whole_second(timestamp, ext);
    let dur = ms(v, if ext { "ms_played" } else { "msPlayed" })?;
    let (media, id, title, artist, album) = if ext {
        let t = uri(text(v, "spotify_track_uri"), &["track"]);
        let ep = uri(text(v, "spotify_episode_uri"), &["episode"]);
        let bk = uri(text(v, "audiobook_chapter_uri"), &["chapter"])
            .or_else(|| uri(text(v, "audiobook_uri"), &["audiobook"]));
        let isvid =
            cx.name.starts_with("Streaming_History_Video_") || cx.name.starts_with("endvideo_");
        if isvid {
            (
                "video",
                t.or(ep),
                text(v, "master_metadata_track_name").or_else(|| text(v, "episode_name")),
                text(v, "master_metadata_album_artist_name")
                    .or_else(|| text(v, "episode_show_name")),
                text(v, "master_metadata_album_album_name"),
            )
        } else if ep.is_some() || text(v, "episode_name").is_some() {
            (
                "podcast",
                ep,
                text(v, "episode_name"),
                text(v, "episode_show_name"),
                None,
            )
        } else if bk.is_some() || text(v, "audiobook_title").is_some() {
            (
                "audiobook",
                bk,
                text(v, "audiobook_chapter_title").or_else(|| text(v, "audiobook_title")),
                None,
                text(v, "audiobook_title"),
            )
        } else {
            (
                if t.is_some() || text(v, "master_metadata_track_name").is_some() {
                    "music"
                } else {
                    "unknown"
                },
                t,
                text(v, "master_metadata_track_name"),
                text(v, "master_metadata_album_artist_name"),
                text(v, "master_metadata_album_album_name"),
            )
        }
    } else if cx.name.contains("_podcast_") || text(v, "episodeName").is_some() {
        (
            "podcast",
            uri(text(v, "episodeUri"), &["episode"]),
            text(v, "episodeName"),
            text(v, "podcastName"),
            None,
        )
    } else if cx.name.contains("_audiobook_") {
        (
            "audiobook",
            uri(text(v, "audiobookUri"), &["audiobook"]),
            text(v, "chapterName").or_else(|| text(v, "audiobookName")),
            None,
            None,
        )
    } else {
        (
            "music",
            uri(
                text(v, "trackUri").or_else(|| text(v, "spotify_track_uri")),
                &["track"],
            ),
            text(v, "trackName"),
            text(v, "artistName"),
            text(v, "albumName"),
        )
    };
    let insert = if staging_update {
        "INSERT INTO temp.atlas_history_update_stage(source,ts,ms,media,uri,title,artist,album,skipped,shuffle,offline,platform,reason_start,reason_end) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)"
    } else {
        "INSERT INTO main.plays(source,ts,ms,media,uri,title,artist,album,skipped,shuffle,offline,platform,reason_start,reason_end) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)"
    };
    let mut q=sql(cx.db.prepare_cached(insert))?;
    sql(q.execute(params![
        cx.kind,
        tt,
        dur,
        media,
        id,
        title,
        artist,
        album,
        flag(v, "skipped"),
        flag(v, "shuffle"),
        flag(v, "offline"),
        plat(v),
        reason(v, "reason_start"),
        reason(v, "reason_end")
    ]))?;
    let id = cx.db.last_insert_rowid();
    let precision = if staging_update {
        "UPDATE temp.atlas_history_update_stage SET exact_second=?2 WHERE id=?1"
    } else {
        "INSERT INTO main.history_update_precision(play_id,exact_second) VALUES(?1,?2)"
    };
    sql(sql(cx.db.prepare_cached(precision))?.execute(params![id,exact]))?;
    Ok(())
}
/// Prevent a compact JSON array with millions of tiny values from turning into
/// a much larger Value tree. Top-level event arrays are consumed incrementally.
fn budget(b: &[u8], seq: bool, c: &AtomicBool) -> R<()> {
    let (mut depth, mut tokens, mut string, mut esc) = (0i32, 0usize, false, false);
    let mut start = 0;
    for (i, &x) in b.iter().enumerate() {
        if i & 65535 == 0 {
            check(c)?
        }
        if string {
            if esc {
                esc = false
            } else if x == b'\\' {
                esc = true
            } else if x == b'"' {
                string = false
            };
            continue;
        }
        match x {
            b'"' => string = true,
            b'[' | b'{' => {
                depth += 1;
                tokens += 1
            }
            b']' | b'}' => depth -= 1,
            b',' => {
                tokens += 1;
                if seq && depth == 1 {
                    tokens = 0;
                    start = i
                }
            }
            b':' => tokens += 1,
            _ => {}
        }
        if depth < 0
            || depth > 80
            || tokens > if seq { 80_000 } else { 1_200_000 }
            || seq && i - start > 4 * 1024 * 1024
        {
            return Err(bad());
        }
    }
    if string || depth != 0 {
        return Err(bad());
    }
    Ok(())
}
struct Rows<'a, 'b> {
    cx: &'a Input<'b>,
    rows: &'a mut u64,
    staging_update: bool,
}
impl<'de> Visitor<'de> for Rows<'_, '_> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("array of data records")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        while let Some(v) = seq.next_element::<V>()? {
            check(self.cx.cancel).map_err(A::Error::custom)?;
            *self.rows += 1;
            if *self.rows > 2_000_000 || !v.is_object() {
                return Err(A::Error::custom("invalid row"));
            }
            if self.cx.kind == "technical" {
                technical(self.cx, &v, *self.rows as i64)
            } else {
                play(self.cx, &v, self.staging_update)
            }
            .map_err(A::Error::custom)?;
        }
        Ok(())
    }
}
pub(super) fn validate_ignored_json(b: &[u8], cancel: &AtomicBool) -> R<()> {
    std::str::from_utf8(b).map_err(|_| bad())?;
    let is_array = b.iter().copied().find(|x| !x.is_ascii_whitespace()) == Some(b'[');
    budget(b, is_array, cancel)?;
    let mut de = serde_json::Deserializer::from_slice(b);
    serde::de::IgnoredAny::deserialize(&mut de).map_err(|_| bad())?;
    de.end().map_err(|_| bad())?;
    check(cancel)
}
fn consume_sequence(cx: &Input, b: &[u8], rows: &mut u64, staging_update: bool) -> R<()> {
    budget(b, true, cx.cancel)?;
    let mut de = serde_json::Deserializer::from_slice(b);
    if de.deserialize_seq(Rows { cx, rows, staging_update }).is_err() {
        check(cx.cancel)?;
        return Err(bad());
    }
    de.end().map_err(|_| bad())
}
pub(super) fn consume_history_update(cx: &Input, b: &[u8], rows: &mut u64) -> R<()> {
    if !matches!(cx.kind, "extended" | "account") || !history_file(cx.name) {
        return Err(bad());
    }
    std::str::from_utf8(b).map_err(|_| bad())?;
    consume_sequence(cx, b, rows, true)
}
pub(super) fn consume(cx: &Input, b: &[u8], rows: &mut u64, pl: &mut i64) -> R<()> {
    std::str::from_utf8(b).map_err(|_| bad())?;
    let s = stem(cx.name).ok_or_else(bad)?;
    if classify(cx.name).is_none() {
        // Unknown files from a recognized export are syntax checked, never persisted.
        return validate_ignored_json(b, cx.cancel);
    }
    if longhist(s) || acchist(s) || cx.kind == "technical" {
        consume_sequence(cx, b, rows, false)?
    } else {
        budget(b, false, cx.cancel)?;
        let v: V = serde_json::from_slice(b).map_err(|_| bad())?;
        if !v.is_object() {
            return Err(bad());
        }
        if s == "YourLibrary" {
            library(cx, &v)?
        } else if let Some(y) = wrapped_year(s) {
            wrapped(cx, &v, y)?
        } else {
            playlists(cx, &v, pl, false)?;
        }
    }
    Ok(())
}
fn library(cx: &Input, v: &V) -> R<()> {
    let mut stmt = sql(cx
        .db
        .prepare_cached("INSERT INTO saved(uri,kind,title,artist,album) VALUES(?,?,?,?,?)"))?;
    let mut matched = false;
    for (k, ty, tk, ak) in [
        ("tracks", "track", "track", "artist"),
        ("albums", "album", "album", "artist"),
        ("artists", "artist", "name", "name"),
        ("episodes", "episode", "name", "show"),
        ("shows", "show", "name", "publisher"),
    ] {
        let Some(items) = v.get(k) else { continue };
        matched = true;
        for row in items.as_array().ok_or_else(bad)? {
            check(cx.cancel)?;
            if !row.is_object() {
                return Err(bad());
            }
            let u = uri(text(row, "uri"), &[ty]);
            let t = text(row, tk);
            if u.is_some() || t.is_some() {
                sql(stmt.execute(params![u, ty, t, text(row, ak), text(row, "album")]))?;
            }
        }
    }
    if !matched {
        return Err(bad());
    }
    Ok(())
}
// Unlike track metadata, a playlist name is user-authored. Retain safe
// original strings including empty and surrounding whitespace. NULL remains
// unavailable; display code may choose a numbered fallback for blank values.
fn playlist_name(v: &V) -> Option<&str> {
    let s = v.get("name")?.as_str()?;
    (s.len() <= 2048 && !s.chars().any(char::is_control)).then_some(s)
}
fn playlist_uri(v: &V) -> Option<String> {
    let a = v.get("playlistUri").filter(|v| !v.is_null());
    let b = v.get("uri").filter(|v| !v.is_null());
    let valid = |v: &V| uri(v.as_str(), &["playlist"]);
    match (a, b) {
        (Some(a), Some(b)) => {
            let x = valid(a)?;
            (valid(b).as_deref() == Some(x.as_str())).then_some(x)
        }
        (Some(v), None) | (None, Some(v)) => valid(v),
        _ => None,
    }
}
/// Shares the original item normalization and list numbering across initial
/// import and a restricted metadata-only refresh. Never deduplicate items.
fn playlists(cx: &Input, v: &V, id: &mut i64, staging: bool) -> R<u64> {
    let (items, lists) = if staging {
        ("INSERT INTO temp.atlas_playlist_refresh_items(list_id,uri,title,artist,album,added_date) VALUES(?,?,?,?,?,?)",
         "INSERT INTO temp.atlas_playlist_refresh_lists(list_id,name,uri) VALUES(?,?,?)")
    } else {
        ("INSERT INTO main.playlist_items(list_id,uri,title,artist,album,added_date) VALUES(?,?,?,?,?,?)",
         "INSERT INTO main.playlist_lists(list_id,name,uri) VALUES(?,?,?)")
    };
    let mut stmt = sql(cx.db.prepare_cached(items))?;
    let mut meta = sql(cx.db.prepare_cached(lists))?;
    let mut inserted = 0u64;
    for list in v.get("playlists").and_then(V::as_array).ok_or_else(bad)? {
        check(cx.cancel)?;
        *id = id
            .checked_add(1)
            .filter(|x| *x <= 200_000)
            .ok_or_else(|| "data.playlist.limit".to_string())?;
        // This includes empty playlists and playlists with no supported items.
        sql(meta.execute(params![*id, playlist_name(list), playlist_uri(list)]))?;
        for item in list.get("items").and_then(V::as_array).ok_or_else(bad)? {
            check(cx.cancel)?;
            let Some(r) = item.get("track").filter(|x| x.is_object()) else {
                continue;
            };
            let u = uri(text(r, "trackUri"), &["track"]);
            let title = text(r, "trackName");
            if u.is_some() || title.is_some() {
                sql(stmt.execute(params![
                    *id,
                    u,
                    title,
                    text(r, "artistName"),
                    text(r, "albumName"),
                    date(text(item, "addedDate"))
                ]))?;
                inserted += 1;
            }
        }
    }
    Ok(inserted)
}
pub(super) fn consume_playlist_refresh(cx: &Input, b: &[u8], id: &mut i64) -> R<u64> {
    if cx.kind != "account" || !playlist_file(cx.name) {
        return Err(bad());
    }
    std::str::from_utf8(b).map_err(|_| bad())?;
    budget(b, false, cx.cancel)?;
    let v: V = serde_json::from_slice(b).map_err(|_| bad())?;
    if !v.is_object() {
        return Err(bad());
    }
    playlists(cx, &v, id, true)
}
pub(super) fn valid_wrapped_uri(raw: &str, kind: &str) -> Option<String> {
    uri(Some(raw), &[kind])
}
pub(super) fn wrapped(cx: &Input, v: &V, year: i64) -> R<()> {
    let mut q = sql(cx.db.prepare_cached(
        "INSERT INTO wrapped(year,metric,rank,uri,label,value) VALUES(?,?,?,?,?,?)",
    ))?;
    let mut put =
        |m: &str, r: Option<i64>, u: Option<String>, l: Option<&str>, n: Option<f64>| -> R<()> {
            check(cx.cancel)?;
            sql(q.execute(params![year, m, r, u, l, n]))?;
            Ok(())
        };
    let integer = |v: &V| {
        v.as_i64()
            .filter(|x| (0..=1_000_000_000_000_000).contains(x))
            .map(|x| x as f64)
    };
    let decimal = |v: &V| {
        v.as_f64()
            .filter(|x| x.is_finite() && *x >= 0.0 && *x <= 1e12)
    };
    let mut matched = false;
    for (path, m) in [
        ("/yearlyMetrics/totalMsListened", "total_ms"),
        ("/topTracks/numUniqueTracks", "unique_tracks"),
        ("/topArtists/numUniqueArtists", "unique_artists"),
        ("/topGenres/totalNumGenres", "total_genres"),
        ("/topAlbums/numCompletedAlbums", "completed_albums"),
        ("/topArtists/topArtistMsPlayed", "top_artist_ms"),
        ("/party/totalNumListeningDays", "listening_days"),
        ("/party/streakNumListeningDays", "streak_days"),
        ("/party/totalNumListeningMinutes", "listening_minutes"),
        ("/party/numArtistsDiscovered", "discovered_artists"),
        ("/listeningAge/listeningAge", "listening_age"),
        ("/listeningAge/windowStartYear", "listening_era_start"),
        ("/topAlbums/topAlbumTimePlayed", "top_album_time"),
        ("/topArtistRace/totalNumArtists", "artist_race_count"),
    ] {
        if let Some(n) = v.pointer(path).and_then(integer) {
            matched = true;
            put(m, None, None, None, Some(n))?
        }
    }
    // Preserve supplied decimal indicators verbatim; no guessed scale or
    // conversion of undocumented percentile/ratio codes.
    for (path, m) in [
        ("/topArtists/topNPercentileFan", "top_artist_fan_indicator"),
        ("/clubs/percentInClub", "club_indicator"),
        ("/party/avgTrackPopularityScore", "avg_popularity"),
        ("/party/multilinguistRankingScore", "multilingual_score"),
        ("/party/weightedMsAvgTempo", "avg_tempo"),
        ("/party/percentListenedExplicit", "explicit_indicator"),
        ("/party/absoluteChaosRankingScore", "chaos_score"),
        ("/party/percentListenedNight", "night_indicator"),
        ("/party/percentListenedTopArtist", "top_artist_indicator"),
        ("/party/percentChillTracks", "chill_indicator"),
        ("/party/percentPartyTracks", "party_indicator"),
    ] {
        if let Some(n) = v.pointer(path).and_then(decimal) {
            matched = true;
            put(m, None, None, None, Some(n))?
        }
    }
    for (path, m) in [
        ("/clubs/userClub", "club"),
        ("/clubs/role", "role"),
        ("/listeningAge/decadePhase", "decade_phase"),
    ] {
        if let Some(s) = v
            .pointer(path)
            .and_then(V::as_str)
            .filter(|s| !s.trim().is_empty() && s.len() <= 640 && !s.chars().any(char::is_control))
        {
            matched = true;
            put(m, None, None, Some(s), None)?
        }
    }
    for (path, m, ty) in [
        ("/topArtists/topArtistUris", "top_artist", "artist"),
        ("/topAlbums/topAlbums", "top_album", "album"),
        ("/topTracks/topTracks", "top_track", "track"),
        ("/topGenres/topGenres", "top_genre", "concept"),
    ] {
        if let Some(a) = v.pointer(path) {
            matched = true;
            let a = a.as_array().ok_or_else(bad)?;
            if a.len() > 100 {
                return Err(bad());
            }
            for (i, item) in a.iter().enumerate() {
                let rank = Some(i as i64 + 1);
                let raw = match ty {
                    "track" => text(item, "trackUri"),
                    "concept" => item.as_str().or_else(|| text(item, "genreUri")),
                    "artist" => item.as_str().or_else(|| text(item, "artistUri")),
                    _ => item.as_str().or_else(|| text(item, "albumUri")),
                };
                let id = uri(raw, &[ty]);
                let label = match ty {
                    "track" => text(item, "trackName").or_else(|| text(item, "name")),
                    "artist" => text(item, "artistName").or_else(|| text(item, "name")),
                    "album" => text(item, "albumName").or_else(|| text(item, "name")),
                    _ => text(item, "genreName")
                        .or_else(|| text(item, "name"))
                        .or_else(|| {
                            item.as_str().filter(|s| {
                                !s.starts_with("spotify:") && !s.chars().all(|c| c.is_ascii_digit())
                            })
                        }),
                }
                .filter(|s| {
                    !s.is_empty()
                        && s.len() <= 640
                        && !s.chars().any(char::is_control)
                        && !s.starts_with("spotify:")
                });
                // Keep identifiers separate from names: concept ids are not
                // genre labels. Preserve only the supplied, valid rankings.
                if id.is_some() || label.is_some() {
                    put(
                        m,
                        rank,
                        id.clone(),
                        label,
                        if ty == "track" {
                            item.get("count").and_then(integer)
                        } else {
                            None
                        },
                    )?;
                    if ty == "track" {
                        if let Some(n) = item.get("msPlayed").and_then(integer) {
                            put("top_track_ms", rank, id, None, Some(n))?
                        }
                    }
                }
            }
        }
    }
    if let Some(a) = v.pointer("/topArtistRace/topArtists") {
        let a = a.as_array().ok_or_else(bad)?;
        if a.len() > 100 {
            return Err(bad());
        }
        for item in a {
            let Some(id) = uri(text(item, "artistUri"), &["artist"]) else {
                continue;
            };
            let Some(months) = item.get("monthsStats").and_then(V::as_array) else {
                continue;
            };
            if months.len() > 12 {
                return Err(bad());
            }
            let mut seen = std::collections::HashSet::new();
            for row in months {
                let Some(month) = text(row, "month").and_then(|m| {
                    [
                        "JANUARY",
                        "FEBRUARY",
                        "MARCH",
                        "APRIL",
                        "MAY",
                        "JUNE",
                        "JULY",
                        "AUGUST",
                        "SEPTEMBER",
                        "OCTOBER",
                        "NOVEMBER",
                        "DECEMBER",
                    ]
                    .iter()
                    .position(|x| *x == m)
                }) else {
                    continue;
                };
                if !seen.insert(month) {
                    return Err(bad());
                }
                if let Some(rank) = row
                    .get("rank")
                    .and_then(V::as_i64)
                    .filter(|x| (1..=100).contains(x))
                {
                    matched = true;
                    put(
                        &format!("artist_month_{:02}", month + 1),
                        Some(rank),
                        Some(id.clone()),
                        None,
                        None,
                    )?;
                }
            }
        }
    }
    if !matched {
        return Err("この年のWrapped形式はまだ対応していません。".into());
    }
    Ok(())
}

fn fixed(s: &str, kind: &str) -> &'static str {
    let k = s.to_ascii_lowercase();
    match kind {
        "connection" => match k.as_str() {
            "wlan" | "wifi" | "wi-fi" | "wireless_lan" => "wifi",
            "gsm" | "gprs" | "edge" | "3g" | "4g" | "5g" | "lte" | "wwan" | "cellular"
            | "mobile" => "cellular",
            "wired" | "ethernet" => "ethernet",
            _ => "other",
        },
        "route" => match k.as_str() {
            "builtinspeaker" | "speaker" | "type_builtin_speaker" | "built_in_speaker" => "speaker",
            "headphones"
            | "wiredheadphones"
            | "type_wired_headset"
            | "type_wired_headphones"
            | "cable"
            | "headset" => "headphones",
            "bluetooth"
            | "bluetootha2dp"
            | "bluetoothhfp"
            | "type_bluetooth_a2dp"
            | "type_bluetooth_sco"
            | "bluetooth_a2dp" => "bluetooth",
            "airplay" => "airplay",
            "usb" | "usbaudio" | "type_usb_device" | "type_usb_headset" => "usb",
            "hdmi" | "type_hdmi" => "hdmi",
            "car" | "caraudio" => "car",
            _ => "other",
        },
        "result" => match k.as_str() {
            "success" | "succeeded" | "ok" => "success",
            "failure" | "failed" | "error" => "failure",
            _ => "other",
        },
        _ => "other",
    }
}
/// Explicit Daylist dictionaries can supply a same-year concept-name candidate.
/// They remain recommendation context, never an authoritative Wrapped label.
fn daylist_concepts(cx: &Input, v: &V, t: i64) -> R<()> {
    let Some(year) = DateTime::from_timestamp(t, 0)
        .and_then(|d| d.checked_add_signed(chrono::Duration::hours(9)))
        .map(|d| d.year())
    else {
        return Ok(());
    };
    let mut q = sql(cx
        .db
        .prepare_cached("INSERT OR IGNORE INTO wrapped_concepts(year,uri,term) VALUES(?,?,?)"))?;
    for (ids, terms) in [
        ("message_title_concepts", "message_title_terms"),
        ("message_description_concepts", "message_description_terms"),
        (
            "message_recsplanation_concepts",
            "message_recsplanation_terms",
        ),
    ] {
        let (Some(ids), Some(terms)) = (
            v.get(ids).and_then(V::as_array),
            v.get(terms).and_then(V::as_array),
        ) else {
            continue;
        };
        if ids.len() != terms.len() || ids.len() > 1000 {
            continue;
        }
        for (raw, term) in ids.iter().zip(terms) {
            check(cx.cancel)?;
            if let (Some(u), Some(term)) = (
                uri(raw.as_str(), &["concept"]),
                term.as_str().map(str::trim).filter(|s| {
                    !s.is_empty() && s.chars().count() <= 120 && !s.chars().any(char::is_control)
                }),
            ) {
                sql(q.execute(params![year, u, term]))?;
            }
        }
    }
    Ok(())
}
fn technical(cx: &Input, v: &V, eid: i64) -> R<()> {
    let kind = tech_name(stem(cx.name).ok_or_else(bad)?);
    let t = text(v, "timestamp_utc")
        .and_then(ts)
        .or_else(|| {
            v.get("context_time")
                .and_then(V::as_i64)
                .filter(|x| (946684800000..=7289654400000).contains(x))
                .map(|ms| ms / 1000)
        })
        .ok_or_else(bad)?;
    let rec = match kind {
        "ReleaseRadarServedRecs" => Some(("release_radar", "message_track_uris")),
        "DaylistGenerated" => Some(("daylist", "message_tracks")),
        "OnRepeatContents" => Some(("on_repeat", "message_contents")),
        "DJTrackServed" => Some(("dj", "message_track_uri")),
        _ => None,
    };
    if let Some((channel, key)) = rec {
        if channel == "daylist" {
            daylist_concepts(cx, v, t)?;
        }
        let mut q = sql(cx
            .db
            .prepare_cached("INSERT INTO recommendations(ts,channel,uri) VALUES(?,?,?)"))?;
        let mut send = |x: &V| -> R<()> {
            check(cx.cancel)?;
            if let Some(u) = uri(x.as_str(), &["track"]) {
                sql(q.execute(params![t, channel, u]))?;
            }
            Ok(())
        };
        match v.get(key) {
            Some(V::String(_)) if channel == "dj" => send(&v[key])?,
            Some(V::Array(a)) if channel != "dj" => {
                if a.len() > 10_000 {
                    return Err(bad());
                }
                for x in a {
                    send(x)?
                }
            }
            Some(V::Null) | None => {}
            _ => return Err(bad()),
        }
        return Ok(());
    }
    let k = match kind {
        "Stutter" | "PlaybackRetry" => "message_track",
        "PlaybackError" => "message_track_id",
        "AudioResolve" => "message_entity_uri",
        "RawCoreStream" => "message_content_uri",
        _ => "",
    };
    let id = uri(text(v, k), &["track", "episode"]);
    let mut q = sql(cx.db.prepare_cached(
        "INSERT INTO tech(event_id,ts,kind,uri,metric,value,category) VALUES(?,?,?,?,?,?,?)",
    ))?;
    let mut put = |m: &str, n: Option<i64>, cat: Option<&str>| -> R<()> {
        sql(q.execute(params![eid, t, kind, id, m, n, cat]))?;
        Ok(())
    };
    put("event", Some(1), None)?;
    if let Some(os) = text(v, "context_os_name").and_then(platform_category) {
        put("platform", None, Some(os))?;
    }
    let metrics: &[(&str, &str, i64, i64)] = match kind {
        "AudioFileSelection" => &[
            ("message_bitrate", "bitrate_bps", 1, 100_000_000),
            (
                "message_target_bitrate",
                "target_bitrate_bps",
                1,
                100_000_000,
            ),
        ],
        "AudioStreamingSettingsReport" => &[
            ("message_play_bitrate_wifi", "wifi_bps", 1, 100_000_000),
            (
                "message_play_bitrate_cellular",
                "cellular_bps",
                1,
                100_000_000,
            ),
            (
                "message_user_selected_play_bitrate_wifi",
                "selected_wifi_bps",
                1,
                100_000_000,
            ),
            (
                "message_user_selected_play_bitrate_cellular",
                "selected_cellular_bps",
                1,
                100_000_000,
            ),
        ],
        "Download" => &[
            ("message_bytes_from_cdn", "cdn_bytes", 0, 1_i64 << 48),
            ("message_bytes_from_cache", "cache_bytes", 0, 1_i64 << 48),
            ("message_bytes_from_ap", "ap_bytes", 0, 1_i64 << 48),
            ("message_bytes_from_wifi", "wifi_bytes", 0, 1_i64 << 48),
            (
                "message_bytes_from_carrier",
                "carrier_bytes",
                0,
                1_i64 << 48,
            ),
            (
                "message_bytes_from_ethernet",
                "ethernet_bytes",
                0,
                1_i64 << 48,
            ),
            (
                "message_bytes_from_unknown",
                "unknown_bytes",
                0,
                1_i64 << 48,
            ),
            ("message_total_time", "download_ms", 0, 604_800_000),
            (
                "message_storage_resolve_latency",
                "cdn_resolve_ms",
                0,
                604_800_000,
            ),
        ],
        "ConnectTransferResult" => &[("message_duration", "transfer_ms", 0, 604_800_000)],
        "AudioResolve" => &[("message_latency_ms", "resolve_ms", 0, 604_800_000)],
        "RawCoreStream" => &[("message_ms_played", "core_played_ms", 0, 31_536_000_000)],
        _ => &[],
    };
    for &(key, m, lo, hi) in metrics {
        if let Some(n) = v
            .get(key)
            .and_then(V::as_i64)
            .filter(|x| (lo..=hi).contains(x))
        {
            put(m, Some(n), None)?
        }
    }
    match kind {
        "AudioStreamingSettingsReport" => {
            for (k, m) in [
                ("message_user_selected_play_bitrate_wifi", "wifi_mode"),
                (
                    "message_user_selected_play_bitrate_cellular",
                    "cellular_mode",
                ),
            ] {
                if let Some(n) = v.get(k).and_then(V::as_i64) {
                    if let Some(mode) = match n {
                        -1 => Some("unset"),
                        0 => Some("automatic"),
                        1..=100_000_000 => Some("fixed"),
                        _ => None,
                    } {
                        put(m, None, Some(mode))?
                    }
                }
            }
        }
        "AudioRouteSegmentEnd" | "ConnectionInfo" | "ConnectTransferResult" => {
            let (key, m) = match kind {
                "AudioRouteSegmentEnd" => ("message_current_route_type", "route"),
                "ConnectionInfo" => ("message_reachability_type", "connection"),
                _ => ("message_result", "result"),
            };
            if let Some(s) = text(v, key) {
                put(m, None, Some(fixed(s, m)))?
            }
        }
        "Stutter" => put("stutter", Some(1), None)?,
        "PlaybackRetry" => put("retry", Some(1), None)?,
        "PlaybackError" => {
            put("playback_error", Some(1), None)?;
            if let Some(b) = flag(v, "message_fatal") {
                put("fatal", Some(i64::from(b)), None)?
            }
        }
        _ => {}
    }
    Ok(())
}
