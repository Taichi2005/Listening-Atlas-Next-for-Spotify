//! Attach only locally evidenced artwork identities. No lookup or playback outside the database.
use rusqlite::{params_from_iter, Connection};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

type Pair = (String, String); // artist, album
type KeyResult<T> = Result<T, String>;

fn sql_failure(_: rusqlite::Error) -> String {
    "画像の識別情報を確認できませんでした。".into()
}

fn spotify_uri(s: &str, kind: &str) -> bool {
    let prefix = format!("spotify:{kind}:");
    s.strip_prefix(&prefix)
        .is_some_and(|id| id.len() == 22 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
}
fn explicit(s: Option<&str>) -> Option<String> {
    let s = s?.trim();
    if s.is_empty() || s.chars().count() > 240 || s.chars().any(char::is_control) {
        return None;
    }
    Some(s.to_owned())
}
fn pair(row: &Value) -> Option<Pair> {
    Some((
        explicit(row["artist"].as_str())?,
        explicit(row["album"].as_str())?,
    ))
}
#[derive(Default)]
struct Candidate {
    track: Option<String>,
    album_uri: Option<String>,
    pair: Option<Pair>,
}

fn candidate(view: &str, group: &str, row: &Value) -> Candidate {
    let uri = row["uri"].as_str().unwrap_or("");
    let track = spotify_uri(uri, "track");
    let album = spotify_uri(uri, "album");
    let name_pair = match view {
        "history" => row["media"] == "music" && (uri.is_empty() || track),
        "rankings" => {
            matches!(group, "track" | "album")
                && row["artworkMedia"] == "music"
                && (uri.is_empty() || track)
        }
        "library" => row["kind"] == "track" && track,
        "playlists" => track,
        "discovery" => track,
        _ => false,
    };
    let track = track
        && match view {
            "history" => row["media"] == "music",
            "rankings" => group == "track" && row["artworkMedia"] == "music",
            "library" => row["kind"] == "track",
            "playlists" | "discovery" => true,
            "wrapped" => matches!(row["metric"].as_str(), Some("top_track" | "top_track_ms")),
            _ => false,
        };
    let album_uri = album
        && match view {
            "library" => row["kind"] == "album",
            "wrapped" => row["metric"] == "top_album",
            _ => false,
        };
    Candidate {
        track: track.then(|| uri.to_owned()),
        album_uri: album_uri.then(|| uri.to_owned()),
        pair: if name_pair { pair(row) } else { None },
    }
}

// The page contains at most 200 items. Query their explicit URIs in indexed lookups once per
// table, independent of the displayed period. A single observed pair may be used only when it
// matches the row's already-present artist/album; never fill in absent values.
#[derive(Default)]
struct Evidence {
    artists: BTreeSet<String>,
    albums: BTreeSet<String>,
    pairs: BTreeSet<Pair>,
}
impl Evidence {
    fn agrees(&self, p: &Pair) -> bool {
        self.artists.len() == 1
            && self.albums.len() == 1
            && self.pairs.len() == 1
            && self.pairs.contains(p)
    }
    fn observe(&mut self, artist: Option<String>, album: Option<String>) {
        if let Some(name) = artist.as_ref() {
            if self.artists.len() < 2 {
                self.artists.insert(name.clone());
            }
        }
        if let Some(name) = album.as_ref() {
            if self.albums.len() < 2 {
                self.albums.insert(name.clone());
            }
        }
        if let (Some(a), Some(b)) = (artist, album) {
            if self.pairs.len() < 2 {
                self.pairs.insert((a, b));
            }
        }
    }
}
fn observed_pairs(
    c: &Connection,
    candidates: &[Candidate],
) -> KeyResult<BTreeMap<String, Evidence>> {
    let ids: BTreeSet<&str> = candidates
        .iter()
        .filter(|k| k.pair.is_some())
        .filter_map(|k| k.track.as_deref())
        .collect();
    let mut found = BTreeMap::<String, Evidence>::new();
    if ids.is_empty() {
        return Ok(found);
    }
    let placeholders = (1..=ids.len())
        .map(|n| format!("?{n}"))
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!(
        "SELECT DISTINCT uri,artist,album FROM (
          SELECT uri,artist,album FROM plays WHERE media='music' AND uri IN ({placeholders}) AND (artist IS NOT NULL OR album IS NOT NULL)
          UNION ALL SELECT uri,artist,album FROM saved WHERE kind='track' AND uri IN ({placeholders}) AND (artist IS NOT NULL OR album IS NOT NULL)
          UNION ALL SELECT uri,artist,album FROM playlist_items WHERE uri IN ({placeholders}) AND (artist IS NOT NULL OR album IS NOT NULL)
        )");
    let mut st = c.prepare(&sql).map_err(sql_failure)?;
    let mut rows = st
        .query(params_from_iter(ids.iter().copied()))
        .map_err(sql_failure)?;
    while let Some(r) = rows.next().map_err(sql_failure)? {
        let uri: String = r.get(0).map_err(sql_failure)?;
        let artist: Option<String> = r.get(1).map_err(sql_failure)?;
        let album: Option<String> = r.get(2).map_err(sql_failure)?;
        // Incomplete rows do not prove an album pair, but a conflicting known artist or
        // album rules one out. Keep at most two distinct values or pairs for each track.
        found
            .entry(uri)
            .or_default()
            .observe(explicit(artist.as_deref()), explicit(album.as_deref()));
    }
    Ok(found)
}

// Two distinct known album IDs under the same artist/title show the name pair is not specific
// enough to select a cover. Saved album URI rows keep their separate, exact identity.
fn ambiguous_albums(c: &Connection, candidates: &[Candidate]) -> KeyResult<BTreeSet<Pair>> {
    let pairs: BTreeSet<&Pair> = candidates.iter().filter_map(|k| k.pair.as_ref()).collect();
    if pairs.is_empty() {
        return Ok(BTreeSet::new());
    }
    let args = pairs
        .iter()
        .flat_map(|pair| [pair.0.as_str(), pair.1.as_str()])
        .collect::<Vec<_>>();
    let values = (0..pairs.len())
        .map(|i| format!("(?{},?{})", i * 2 + 1, i * 2 + 2))
        .collect::<Vec<_>>()
        .join(",");
    let sql=format!("WITH requested(artist,album) AS (VALUES {values})
        SELECT r.artist,r.album FROM requested r
        JOIN saved s ON trim(s.artist)=r.artist AND coalesce(nullif(trim(s.album),''),trim(s.title))=r.album
        WHERE s.kind='album' AND length(s.uri)=36 AND substr(s.uri,1,14)='spotify:album:' AND substr(s.uri,15) NOT GLOB '*[^A-Za-z0-9]*'
        GROUP BY r.artist,r.album HAVING count(DISTINCT s.uri)>1");
    let mut st = c.prepare(&sql).map_err(sql_failure)?;
    let rs = st
        .query_map(params_from_iter(args), |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(sql_failure)?;
    rs.collect::<rusqlite::Result<BTreeSet<Pair>>>()
        .map_err(sql_failure)
}

pub(super) fn attach(
    c: &Connection,
    view: &str,
    opts: &Value,
    result: &mut Value,
) -> KeyResult<()> {
    if !matches!(
        view,
        "history" | "rankings" | "library" | "playlists" | "discovery" | "wrapped"
    ) {
        return Ok(());
    }
    let group = opts["group"].as_str().unwrap_or("track");
    let Some(rows) = result["rows"].as_array_mut() else {
        return Ok(());
    };
    let candidates = rows
        .iter()
        .map(|r| candidate(view, group, r))
        .collect::<Vec<_>>();
    let observed = observed_pairs(c, &candidates)?;
    let collisions = ambiguous_albums(c, &candidates)?;
    for (row, k) in rows.iter_mut().zip(candidates) {
        let mut key = Map::new();
        if let Some(track) = k.track.as_deref() {
            key.insert("track".into(), json!(track));
        }
        if let Some(album) = k.album_uri {
            key.insert("album".into(), json!(album));
        } else if let Some(pair) = k.pair.filter(|pair| {
            !collisions.contains(pair)
                && k.track
                    .as_ref()
                    .is_none_or(|uri| observed.get(uri).is_some_and(|e| e.agrees(pair)))
        }) {
            key.insert("artist".into(), json!(pair.0));
            key.insert("album".into(), json!(pair.1));
        }
        if !key.is_empty() {
            row["artworkKey"] = Value::Object(key);
        }
        // Internal type evidence is not a visible row field.
        if let Some(r) = row.as_object_mut() {
            r.remove("artworkMedia");
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests;
