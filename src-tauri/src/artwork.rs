//! Validated jacket thumbnails. This module itself never fetches images.
//! The SQLite file belongs to one local profile; nothing here looks at other profiles.
mod raster;
#[cfg(test)]
mod tests;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;

pub(crate) const MAX_INPUT_BYTES: usize = 8 * 1024 * 1024;
const MAX_KEYS: usize = 16;
const MAX_PNG: usize = 512 * 1024;
const MAX_PROFILE_BYTES: i64 = 64 * 1024 * 1024;
const MAX_PROFILE_ITEMS: i64 = 2_000;
type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtworkKey {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
}

/// Scope 0 = canonical track URI; 1 = canonical album URI; 2 = exact
/// displayed artist and album name pair. They cannot collide with one another.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Target {
    scope: u8,
    first: String,
    second: String,
}

fn db<T>(r: rusqlite::Result<T>) -> Result<T> {
    r.map_err(|_| "画像の保存領域を読み書きできませんでした。".to_owned())
}

pub fn init(c: &Connection) -> Result<()> {
    db(c.execute_batch(
        "CREATE TABLE IF NOT EXISTS artwork(
          scope INTEGER NOT NULL CHECK(scope IN(0,1,2)),
          first_key TEXT NOT NULL,
          second_key TEXT NOT NULL,
          mime TEXT NOT NULL DEFAULT 'image/png' CHECK(mime='image/png'),
          png BLOB NOT NULL CHECK(length(png) BETWEEN 1 AND 524288),
          PRIMARY KEY(scope,first_key,second_key)
         ) WITHOUT ROWID;",
    ))
}

fn key_error() -> String {
    "画像を設定する曲ID、またはアルバム名とアーティスト名が確認できません。".into()
}

fn canonical_uri(raw: &str, kind: &str, bare: bool) -> Option<String> {
    let prefix = format!("spotify:{kind}:");
    let id = raw.strip_prefix(&prefix).or_else(|| bare.then_some(raw))?;
    if id.len() == 22 && id.bytes().all(|b| b.is_ascii_alphanumeric()) {
        Some(format!("{prefix}{id}"))
    } else {
        None
    }
}

fn name(raw: &str) -> Result<String> {
    let s = raw.trim();
    if s.is_empty() || s.len() > 2048 || s.chars().any(char::is_control) {
        return Err(key_error());
    }
    // Conservative: no case-folding, NFKC, whitespace collapsing, or aliasing.
    Ok(s.to_owned())
}

fn normalize(key: &ArtworkKey) -> Result<ArtworkKey> {
    let track = key
        .track
        .as_deref()
        .map(|s| canonical_uri(s, "track", true).ok_or_else(key_error))
        .transpose()?;
    let (album, artist) = match (key.album.as_deref(), key.artist.as_deref()) {
        (None, None) => (None, None),
        (Some(s), None) if canonical_uri(s, "album", false).is_some() => {
            (canonical_uri(s, "album", false), None)
        }
        (Some(s), Some(a)) => (Some(name(s)?), Some(name(a)?)),
        // Incomplete display metadata may accompany a valid song URI; it
        // contributes no album fallback, and is not persisted or echoed.
        (Some(_), None) | (None, Some(_)) if track.is_some() => (None, None),
        _ => return Err(key_error()),
    };
    if track.is_none() && album.is_none() {
        return Err(key_error());
    }
    Ok(ArtworkKey {
        track,
        album,
        artist,
    })
}

fn track_target(key: &ArtworkKey) -> Option<Target> {
    Some(Target {
        scope: 0,
        first: key.track.clone()?,
        second: String::new(),
    })
}
fn album_target(key: &ArtworkKey) -> Option<Target> {
    let a = key.album.clone()?;
    Some(match &key.artist {
        Some(artist) => Target {
            scope: 2,
            first: artist.clone(),
            second: a,
        },
        None => Target {
            scope: 1,
            first: a,
            second: String::new(),
        },
    })
}
fn source(target: &Target) -> &'static str {
    if target.scope == 0 {
        "track"
    } else {
        "album"
    }
}

/// If the profile already supplies two distinct Spotify album IDs for the
/// same displayed artist/title pair, that pair must not receive a shared image.
/// A URI-only album image stays independent, and a track image is not affected.
/// The old exports do not identify every edition; no guessed URI mapping.
fn has_saved(c: &Connection) -> Result<bool> {
    db(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='saved')",
        [],
        |r| r.get::<_, bool>(0),
    ))
}
pub(crate) fn album_name_ambiguous(c: &Connection, artist: &str, album: &str) -> Result<bool> {
    if !has_saved(c)? {
        return Ok(false);
    }
    db(c.query_row(
        "SELECT COUNT(DISTINCT uri)>1 FROM saved
          WHERE kind='album' AND trim(artist)=?1
          AND coalesce(nullif(trim(album),''),trim(title))=?2
          AND length(uri)=36 AND substr(uri,1,14)='spotify:album:' AND substr(uri,15) NOT GLOB '*[^A-Za-z0-9]*'",
        params![artist.trim(), album.trim()], |r| r.get(0)
    ))
}
fn ambiguous(c: &Connection, target: &Target) -> Result<bool> {
    if target.scope != 2 {
        return Ok(false);
    }
    album_name_ambiguous(c, &target.first, &target.second)
}
fn ensure_unambiguous(c: &Connection, target: &Target) -> Result<()> {
    if ambiguous(c, target)? {
        return Err("同じ名義・盤名の別アルバムが記録されています。曲ごと、またはアルバムIDごとに画像を設定してください。".into());
    }
    Ok(())
}

fn get(c: &Connection, target: &Target) -> Result<Option<String>> {
    // Check length and MIME before obtaining a BLOB from SQLite (including
    // an existing damaged or manually altered profile). Never read a huge
    // BLOB into memory just to reject it.
    let row: Option<Option<Vec<u8>>> = db(c.query_row(
        "SELECT CASE WHEN mime='image/png' AND typeof(png)='blob' AND length(png) BETWEEN 1 AND 524288
          THEN png ELSE NULL END FROM artwork
          WHERE scope=?1 AND first_key=?2 AND second_key=?3",
        params![target.scope, target.first, target.second], |r| r.get::<_, Option<Vec<u8>>>(0)
    ).optional())?;
    match row {
        None => Ok(None),
        Some(Some(png)) => {
            raster::validate_stored_png(&png)
                .map_err(|_| "保存画像が破損しています。画像を入れ直してください。".to_string())?;
            Ok(Some(data_url(&png)))
        }
        Some(None) => Err("保存画像が破損しています。画像を入れ直してください。".into()),
    }
}
/// The exact same bounded decoder used for the explicit local image picker.
pub(crate) fn sanitize_thumbnail(bytes: Vec<u8>) -> Result<Vec<u8>> {
    raster::thumbnail(bytes)
}

pub(crate) fn sanitize_studio_png(bytes: &[u8]) -> Result<Vec<u8>> {
    raster::studio_png(bytes)
}

fn data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", STANDARD.encode(png))
}

/// Output order matches input order (including duplicates); one invalid key
/// rejects the request, so no partial/misaligned results can reach the UI.
/// Both key count and bytes per blob are bounded, limiting base64 IPC size.
pub fn lookup(c: &Connection, items: &[ArtworkKey]) -> Result<Value> {
    if items.len() > MAX_KEYS {
        return Err("一度に照会できる画像は16件までです。".into());
    }
    let keys = items.iter().map(normalize).collect::<Result<Vec<_>>>()?;
    let mut out = Vec::with_capacity(items.len());
    for key in keys {
        let mut found = None;
        let mut from = None;
        if let Some(track) = track_target(&key) {
            if let Some(data) = get(c, &track)? {
                from = Some(source(&track));
                found = Some(data);
            }
        }
        if found.is_none() {
            if let Some(album) = album_target(&key) {
                if !ambiguous(c, &album)? {
                    if let Some(data) = get(c, &album)? {
                        from = Some(source(&album));
                        found = Some(data);
                    }
                }
            }
        }
        out.push(json!({"key":key,"source":from,"data":found}));
    }
    Ok(json!({"items":out}))
}

/// The caller obtains the path from an explicit native file-picker selection.
/// Only a bounded, re-encoded PNG is committed; any failure leaves the
/// previous image untouched. Quota checks and upsert are one SQLite statement.
pub fn put(c: &Connection, key: &ArtworkKey, path: &Path) -> Result<Value> {
    let key = normalize(key)?;
    let target = track_target(&key)
        .or_else(|| album_target(&key))
        .ok_or_else(key_error)?;
    ensure_unambiguous(c, &target)?;
    let png = raster::load_thumbnail(path)?;
    if png.is_empty() || png.len() > MAX_PNG {
        return Err("画像の保存サイズが上限を超えています。".into());
    }
    let album_guard = if target.scope == 2 && has_saved(c)? {
        "AND (SELECT count(DISTINCT uri) FROM saved
           WHERE kind='album' AND trim(artist)=?2 AND coalesce(nullif(trim(album),''),trim(title))=?3
           AND length(uri)=36 AND substr(uri,1,14)='spotify:album:' AND substr(uri,15) NOT GLOB '*[^A-Za-z0-9]*')<=1"
    } else {
        ""
    };
    let sql = format!(
        "INSERT INTO artwork(scope,first_key,second_key,png)
          SELECT ?1,?2,?3,?4 WHERE (
           SELECT coalesce(sum(length(png)),0) FROM artwork
           WHERE NOT(scope=?1 AND first_key=?2 AND second_key=?3)
          )+length(?4)<=?5 AND (
           SELECT count(*) FROM artwork
           WHERE NOT(scope=?1 AND first_key=?2 AND second_key=?3)
          )<?6
          {album_guard}
          ON CONFLICT(scope,first_key,second_key) DO UPDATE SET png=excluded.png"
    );
    let changed = db(c.execute(
        &sql,
        params![
            target.scope,
            target.first,
            target.second,
            png,
            MAX_PROFILE_BYTES,
            MAX_PROFILE_ITEMS
        ],
    ))?;
    if changed != 1 {
        return Err(
            "画像保存の上限、またはアルバムの識別条件に達しました。既存の画像は保存したままです。"
                .into(),
        );
    }
    Ok(json!({"source":source(&target),"data":data_url(&png)}))
}

/// Deletes just the explicitly chosen scope; deleting a track override lets
/// its album fallback become visible but never deletes that shared image.
pub fn remove(c: &Connection, key: &ArtworkKey) -> Result<()> {
    let key = normalize(key)?;
    let t = track_target(&key)
        .or_else(|| album_target(&key))
        .ok_or_else(key_error)?;
    db(c.execute(
        "DELETE FROM artwork WHERE scope=?1 AND first_key=?2 AND second_key=?3",
        params![t.scope, t.first, t.second],
    ))?;
    Ok(())
}
