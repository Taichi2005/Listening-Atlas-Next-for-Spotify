//! Explicit personal recollections; never overwrite or manufacture official rows.
use super::{sql, R};
use rusqlite::{params, Connection};
use serde_json::{json, Value};

pub(crate) fn init(c: &Connection) -> R<()> {
    sql(c.execute_batch(
        "CREATE TABLE IF NOT EXISTS wrapped_notes(
 year INTEGER NOT NULL,category TEXT NOT NULL,rank INTEGER NOT NULL,
 label TEXT NOT NULL,uri TEXT,note TEXT,anchor_uri TEXT,PRIMARY KEY(year,category,rank));",
    ))?;
    if !has_anchor(c)? {
        sql(c.execute_batch("ALTER TABLE wrapped_notes ADD COLUMN anchor_uri TEXT"))?;
    }
    Ok(())
}
fn has_anchor(c: &Connection) -> R<bool> {
    sql(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('wrapped_notes') WHERE name='anchor_uri')",
        [],
        |r| r.get(0),
    ))
}
fn genre_anchor(c: &Connection, year: i64, rank: i64) -> R<Option<String>> {
    let has_official = sql(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='wrapped')",
        [],
        |r| r.get::<_, bool>(0),
    ))?;
    if !has_official {
        return Ok(None);
    }
    let mut q=sql(c.prepare("SELECT DISTINCT coalesce(uri,label) FROM wrapped WHERE year=?1 AND metric='top_genre' AND rank=?2 LIMIT 2"))?;
    let iter = sql(q.query_map(params![year, rank], |r| r.get::<_, Option<String>>(0)))?;
    let values = sql(iter.collect::<rusqlite::Result<Vec<_>>>())?;
    if values.len() == 1 {
        Ok(values[0]
            .as_deref()
            .and_then(|s| super::normalize::valid_wrapped_uri(s, "concept")))
    } else {
        Ok(None)
    }
}
fn key(year: i64, category: &str, rank: i64) -> R<Option<&'static str>> {
    if !(1970..=2200).contains(&year) {
        return Err("年の指定が不正です。".into());
    }
    let ranked = matches!(
        category,
        "top_track" | "top_artist" | "top_album" | "top_genre"
    );
    if (ranked && !(1..=20).contains(&rank)) || (!ranked && rank != 1) {
        return Err("順位の指定が不正です。".into());
    }
    let ty = match category {
        "top_track" => Some("track"),
        "top_artist" => Some("artist"),
        "top_album" => Some("album"),
        "top_genre" | "club" | "role" | "listening_age" | "sound_status" | "listening_place"
        | "title" => None,
        _ => return Err("補足の種類が不正です。".into()),
    };
    Ok(ty)
}
fn plain(s: &str, max: usize, optional: bool) -> R<Option<String>> {
    let s = s.trim();
    if s.is_empty() && optional {
        return Ok(None);
    }
    if s.is_empty()
        || s.len() > max * 4
        || s.chars().count() > max
        || s.chars().any(char::is_control)
    {
        return Err("補足の文字数または形式が不正です。".into());
    }
    Ok(Some(s.into()))
}
pub(crate) fn put(
    c: &Connection,
    year: i64,
    category: &str,
    rank: i64,
    label: &str,
    uri: Option<&str>,
    note: Option<&str>,
) -> R<()> {
    let ty = key(year, category, rank)?;
    let label = plain(label, 160, false)?.unwrap();
    let note = note.map(|s| plain(s, 500, true)).transpose()?.flatten();
    let uri = uri
        .filter(|s| !s.is_empty())
        .map(|s| {
            let t = ty.ok_or_else(|| "この種類はSpotify IDを指定できません。".to_owned())?;
            super::normalize::valid_wrapped_uri(s, t)
                .ok_or_else(|| "Spotify IDの形式が不正です。".to_owned())
        })
        .transpose()?;
    init(c)?;
    let anchor = if category == "top_genre" {
        genre_anchor(c, year, rank)?
    } else {
        None
    };
    sql(c.execute("INSERT INTO wrapped_notes(year,category,rank,label,uri,note,anchor_uri) VALUES(?,?,?,?,?,?,?)
 ON CONFLICT(year,category,rank) DO UPDATE SET label=excluded.label,uri=excluded.uri,note=excluded.note,anchor_uri=excluded.anchor_uri",params![year,category,rank,label,uri,note,anchor]))?;
    Ok(())
}
pub(crate) fn remove(c: &Connection, year: i64, category: &str, rank: i64) -> R<()> {
    key(year, category, rank)?;
    init(c)?;
    sql(c.execute(
        "DELETE FROM wrapped_notes WHERE year=?1 AND category=?2 AND rank=?3",
        params![year, category, rank],
    ))?;
    Ok(())
}
pub(crate) fn exists(c: &Connection) -> R<bool> {
    sql(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='wrapped_notes')",
        [],
        |r| r.get(0),
    ))
}
pub(crate) fn read(c: &Connection, year: i64) -> R<Vec<Value>> {
    if !exists(c)? {
        return Ok(Vec::new());
    }
    let anchor = if has_anchor(c)? { "anchor_uri" } else { "NULL" };
    let mut q=sql(c.prepare(&format!("SELECT category,rank,label,uri,note,{anchor} FROM wrapped_notes WHERE year=? ORDER BY category,rank LIMIT 100")))?;
    let iter=sql(q.query_map([year],|r|Ok(json!({"year":year,"category":r.get::<_,String>(0)?,"rank":r.get::<_,i64>(1)?,"label":r.get::<_,String>(2)?,"uri":r.get::<_,Option<String>>(3)?,"note":r.get::<_,Option<String>>(4)?,"anchorUri":r.get::<_,Option<String>>(5)?}))))?;
    sql(iter.collect::<rusqlite::Result<Vec<_>>>())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn personal_data_is_separate_bounded_and_reversible() {
        let c = Connection::open_in_memory().unwrap();
        let other = Connection::open_in_memory().unwrap();
        assert!(put(&c, 2025, "invalid", 1, "name", None, None).is_err());
        assert!(put(&c, 2025, "top_genre", 21, "name", None, None).is_err());
        assert!(put(
            &c,
            2025,
            "top_track",
            1,
            "name",
            Some("https://invalid.example/"),
            None
        )
        .is_err());
        put(
            &c,
            2025,
            "top_genre",
            1,
            "Synthetic Genre",
            None,
            Some("Synthetic note"),
        )
        .unwrap();
        put(&c, 2025, "top_genre", 1, "Edited", None, None).unwrap();
        assert_eq!(read(&c, 2025).unwrap()[0]["label"], "Edited");
        assert!(read(&other, 2025).unwrap().is_empty());
        assert!(put(&c, 2025, "top_genre", 1, "", None, None).is_err());
        assert_eq!(read(&c, 2025).unwrap()[0]["label"], "Edited");
        remove(&c, 2025, "top_genre", 1).unwrap();
        assert!(read(&c, 2025).unwrap().is_empty());
    }
}
