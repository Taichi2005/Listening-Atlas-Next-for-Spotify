//! Local, exact identity drill-down. No catalogue or network lookup.
use super::{cell, choice, cols, err, integer, records, stat, sval, Filters, Out, Page, BASE_NOTE};
use rusqlite::{params_from_iter, Connection};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

const DETAIL_NOTE:&str="再生は0ms超の記録、30秒以上は記録時間が30,000ms以上の件数です。再生時間は既知の非負時間のみを合計し、全件不明なら空欄。初回・直近は取得済み履歴の記録であり、Spotify利用全体を保証しません。名称グループは同一録音・同一アーティストID・同一盤IDを保証しません。検索は表示する履歴だけを絞り、集計は選択期間全体です。";
const EVENT_SQL:&str="id,ts,datetime(ts,'unixepoch','+9 hours') at,title,artist,album,media,uri,CASE WHEN ms>=0 THEN ms END ms,skipped,shuffle,offline,platform,reason_start,reason_end,source";
const EVENT_COLUMNS: &[(&str, &str, &str)] = &[
    ("at", "記録日時（JST）", "text"),
    ("title", "タイトル", "text"),
    ("artist", "名義", "text"),
    ("album", "アルバム", "text"),
    ("ms", "記録時間", "duration"),
    ("media", "種類", "media"),
    ("skipped", "スキップ", "boolean"),
    ("shuffle", "シャッフル", "boolean"),
    ("offline", "オフライン", "boolean"),
    ("platform", "環境", "text"),
    ("reason_start", "開始理由", "text"),
    ("reason_end", "終了理由", "text"),
];
const TRACK_KEY:&str="CASE WHEN nullif(uri,'') IS NOT NULL THEN 'uri|'||uri ELSE printf('fields|%Q|%Q|%Q|%Q',media,title,artist,album) END";
const ARTIST_KEY: &str = "printf('artist|%Q|%Q',media,artist)";
const ALBUM_KEY: &str = "printf('album|%Q|%Q|%Q',media,artist,album)";

fn text(v: &Value) -> Option<String> {
    let s = v.as_str()?;
    (!s.trim().is_empty() && s.len() <= 2048 && !s.chars().any(char::is_control))
        .then(|| s.to_owned())
}
fn required(v: &Value, k: &str) -> Out<String> {
    text(&v[k]).ok_or_else(|| format!("詳細の条件 {k} がありません。"))
}
fn optional_field(v: &Value, k: &str) -> Out<Option<String>> {
    match v.get(k) {
        Some(Value::Null) => Ok(None),
        Some(x) => text(x)
            .map(Some)
            .ok_or_else(|| format!("詳細の条件 {k} が不正です。")),
        None => Err(format!("詳細の条件 {k} を明示してください。")),
    }
}
fn valid_uri(s: &str) -> bool {
    let mut p = s.split(':');
    p.next() == Some("spotify")
        && matches!(
            p.next(),
            Some("track" | "episode" | "audiobook" | "chapter")
        )
        && p.next()
            .is_some_and(|id| id.len() == 22 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
        && p.next().is_none()
}
fn media(s: &str) -> bool {
    matches!(s, "music" | "podcast" | "audiobook" | "video" | "unknown")
}
fn uri_media(s: &str) -> Option<&'static str> {
    if !valid_uri(s) {
        return None;
    }
    Some(if s.starts_with("spotify:track:") {
        "music"
    } else if s.starts_with("spotify:episode:") {
        "podcast"
    } else {
        "audiobook"
    })
}
#[derive(Clone, Debug)]
enum Target {
    Uri(String),
    Fields {
        media: String,
        title: String,
        artist: Option<String>,
        album: Option<String>,
    },
    Event(i64),
    Artist {
        media: String,
        artist: String,
    },
    Album {
        media: String,
        artist: String,
        album: String,
    },
}
impl Target {
    fn filter(&self, f: &mut Filters) {
        match self {
            Self::Uri(uri) => {
                let p = f.arg(uri.clone());
                f.terms.push(format!("uri={p}"));
            }
            Self::Fields {
                media,
                title,
                artist,
                album,
            } => {
                f.terms.push("nullif(uri,'') IS NULL".into());
                for (field, value) in [
                    ("media", Some(media)),
                    ("title", Some(title)),
                    ("artist", artist.as_ref()),
                    ("album", album.as_ref()),
                ] {
                    let p = f.arg(
                        value
                            .cloned()
                            .map(rusqlite::types::Value::Text)
                            .unwrap_or(rusqlite::types::Value::Null),
                    );
                    f.terms.push(format!("{field} IS {p}"));
                }
            }
            Self::Event(id) => {
                let p = f.arg(*id);
                f.terms.push(format!("id={p}"));
            }
            Self::Artist { media, artist } => {
                let m = f.arg(media.clone());
                let a = f.arg(artist.clone());
                f.terms.push(format!("media={m} AND artist={a}"));
            }
            Self::Album {
                media,
                artist,
                album,
            } => {
                let m = f.arg(media.clone());
                let a = f.arg(artist.clone());
                let b = f.arg(album.clone());
                f.terms
                    .push(format!("media={m} AND artist={a} AND album={b}"));
            }
        }
    }
    fn link(&self) -> Value {
        match self {
            Self::Uri(s) => json!({"view":"track_detail","opts":{"uri":s}}),
            Self::Fields {
                media,
                title,
                artist,
                album,
            } => {
                json!({"view":"track_detail","opts":{"media":media,"title":title,"artist":artist,"album":album}})
            }
            Self::Event(id) => json!({"view":"track_detail","opts":{"eventId":id}}),
            Self::Artist { media, artist } => {
                json!({"view":"artist_detail","opts":{"media":media,"artist":artist}})
            }
            Self::Album {
                media,
                artist,
                album,
            } => {
                json!({"view":"album_detail","opts":{"media":media,"artist":artist,"album":album}})
            }
        }
    }
    fn identity(&self) -> &'static str {
        match self {
            Self::Uri(_) => "uri",
            Self::Fields { .. } => "fields",
            Self::Event(_) => "event",
            Self::Artist { .. } => "artist",
            Self::Album { .. } => "album",
        }
    }
    fn uri(&self) -> Option<&str> {
        if let Self::Uri(uri) = self {
            Some(uri)
        } else {
            None
        }
    }
}
fn field_target(row: &Value, kind: &str) -> Option<Target> {
    let m = text(&row["media"]).or_else(|| text(&row["artworkMedia"]))?;
    if !media(&m) {
        return None;
    }
    let a = text(&row["artist"]);
    let album = text(&row["album"]);
    match kind {
        "artist" => Some(Target::Artist {
            media: m,
            artist: a?,
        }),
        "album" => Some(Target::Album {
            media: m,
            artist: a?,
            album: album?,
        }),
        _ => {
            let title = text(&row["title"])?;
            if a.is_none() && album.is_none() {
                return None;
            }
            Some(Target::Fields {
                media: m,
                title,
                artist: a,
                album,
            })
        }
    }
}
fn track_from_row(row: &Value, allow_fields: bool, allow_event: bool) -> Option<Target> {
    if let Some(uri) = text(&row["uri"]) {
        if valid_uri(&uri) {
            return Some(Target::Uri(uri));
        }
        // A malformed or unsupported URI must not be matched by its display name.
    } else if allow_fields && (row["uri"].is_null() || row["uri"].as_str() == Some("")) {
        if let Some(t) = field_target(row, "track") {
            return Some(t);
        }
    }
    if allow_event {
        row["id"].as_i64().filter(|id| *id > 0).map(Target::Event)
    } else {
        None
    }
}
fn event(c: &Connection, id: i64) -> Out<Option<Value>> {
    if id < 1 {
        return Err("履歴番号が不正です。".into());
    }
    let rows = records(
        c,
        &format!("SELECT {EVENT_SQL} FROM history WHERE id=?1 LIMIT 1"),
        &[id.into()],
    )?;
    Ok(rows.into_iter().next())
}
fn parse_target(c: &Connection, view: &str, o: &Value) -> Out<(Target, Option<Value>)> {
    let fixed_media = || -> Out<String> {
        let m = required(o, "media")?;
        if !media(&m) {
            return Err("詳細の種類が不正です。".into());
        }
        Ok(m)
    };
    match view {
        "artist_detail" => Ok((
            Target::Artist {
                media: fixed_media()?,
                artist: required(o, "artist")?,
            },
            None,
        )),
        "album_detail" => Ok((
            Target::Album {
                media: fixed_media()?,
                artist: required(o, "artist")?,
                album: required(o, "album")?,
            },
            None,
        )),
        "track_detail" => {
            let uri = match o.get("uri") {
                None | Some(Value::Null) => None,
                Some(v) => Some(
                    text(v)
                        .filter(|s| valid_uri(s))
                        .ok_or_else(|| "作品のURIが不正です。".to_owned())?,
                ),
            };
            if let Some(id) = integer(o, "eventId")? {
                let row = event(c, id)?.ok_or_else(|| {
                    "このプロファイルの主履歴に指定の記録がありません。".to_owned()
                })?;
                if let Some(expected) = uri.as_deref() {
                    if row["uri"].as_str() != Some(expected) {
                        return Err("履歴記録と作品URIが一致しません。".into());
                    }
                }
                let t = track_from_row(&row, true, true).unwrap_or(Target::Event(id));
                return Ok((t, Some(row)));
            }
            if let Some(uri) = uri {
                return Ok((Target::Uri(uri), None));
            }
            let m = fixed_media()?;
            let title = required(o, "title")?;
            let artist = optional_field(o, "artist")?;
            let album = optional_field(o, "album")?;
            if artist.is_none() && album.is_none() {
                return Err("曲IDのない作品には、名義または盤と履歴の手掛かりが必要です。".into());
            }
            Ok((
                Target::Fields {
                    media: m,
                    title,
                    artist,
                    album,
                },
                None,
            ))
        }
        _ => Err("対応しない詳細画面です。".into()),
    }
}
fn stats(c: &Connection, f: &Filters) -> Out<Value> {
    let sql=format!("SELECT min(source) source,count(*) events,count(CASE WHEN ms>0 THEN 1 END) plays,count(CASE WHEN ms>=30000 THEN 1 END) plays30,sum(CASE WHEN ms>=0 THEN ms END) ms,count(DISTINCT CASE WHEN ms>0 THEN date(ts,'unixepoch','+9 hours') END) days,count(CASE WHEN ms=0 THEN 1 END) zero,count(CASE WHEN ms IS NULL OR ms<0 THEN 1 END) missing,datetime(min(ts),'unixepoch','+9 hours') firstAt,datetime(max(ts),'unixepoch','+9 hours') lastAt,datetime(min(CASE WHEN ms>0 THEN ts END),'unixepoch','+9 hours') firstPlayAt,datetime(max(CASE WHEN ms>0 THEN ts END),'unixepoch','+9 hours') lastPlayAt FROM history{}",f.sql());
    let mut row = records(c, &sql, &f.args)?.remove(0);
    row["revisits"] = json!((row["days"].as_i64().unwrap_or(0) - 1).max(0));
    row["sourceLabel"] = json!(match row["source"].as_str() {
        Some("extended") => "長期履歴",
        Some("account") => "通常履歴",
        _ => "該当記録なし",
    });
    Ok(row)
}
fn table(c: &Connection, name: &str) -> Out<bool> {
    c.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
        [name],
        |r| r.get(0),
    )
    .map_err(err)
}
fn has_account(c: &Connection) -> Out<bool> {
    if table(c, "sources")? {
        return c
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sources WHERE kind='account')",
                [],
                |r| r.get(0),
            )
            .map_err(err);
    }
    // Anonymous unit-test schemas and older local snapshots may lack source metadata.
    // Do not label a missing record as "not saved" without evidence of an account export.
    let saved = if table(c, "saved")? {
        cell(c, "SELECT EXISTS(SELECT 1 FROM saved)", &[])? != 0
    } else {
        false
    };
    let playlists = if table(c, "playlist_items")? {
        cell(c, "SELECT EXISTS(SELECT 1 FROM playlist_items)", &[])? != 0
    } else {
        false
    };
    Ok(saved || playlists)
}
fn account_status(c: &Connection, uri: Option<&str>) -> Out<(Value, Value)> {
    let Some(uri) = uri.filter(|u| valid_uri(u)) else {
        return Ok((Value::Null, Value::Null));
    };
    if !has_account(c)? {
        return Ok((Value::Null, Value::Null));
    }
    let saved = cell(
        c,
        "SELECT EXISTS(SELECT 1 FROM saved WHERE uri=?1)",
        &[uri.to_owned().into()],
    )? != 0;
    let lists = cell(
        c,
        "SELECT count(DISTINCT list_id) FROM playlist_items WHERE uri=?1",
        &[uri.to_owned().into()],
    )?;
    Ok((json!(saved), json!(lists)))
}
fn add_account(c: &Connection, uri: Option<&str>, row: &mut Value) -> Out<()> {
    let (saved, lists) = account_status(c, uri)?;
    row["saved"] = saved;
    row["playlistCount"] = lists;
    Ok(())
}
fn series(c: &Connection, f: &Filters, month: bool) -> Out<Vec<Value>> {
    let key = if month {
        "strftime('%Y-%m',ts,'unixepoch','+9 hours')"
    } else {
        "strftime('%Y',ts,'unixepoch','+9 hours')"
    };
    let rows=records(c,&format!("SELECT {key} key,count(*) events,count(CASE WHEN ms>0 THEN 1 END) plays,count(CASE WHEN ms>=30000 THEN 1 END) plays30,sum(CASE WHEN ms>=0 THEN ms END) ms,count(CASE WHEN ms=0 THEN 1 END) zero,count(CASE WHEN ms IS NULL OR ms<0 THEN 1 END) missing FROM history{} GROUP BY key ORDER BY key LIMIT 3001",f.sql()),&f.args)?;
    if rows.len() > 3000 {
        return Err("詳細の表示期間が長すぎます。期間を絞ってください。".into());
    }
    Ok(rows)
}
fn top(rows: &[Value]) -> Vec<Value> {
    let mut v: Vec<_> = rows
        .iter()
        .filter(|r| r["ms"].as_i64().unwrap_or(0) > 0)
        .cloned()
        .collect();
    v.sort_by(|a, b| {
        b["ms"]
            .as_i64()
            .cmp(&a["ms"].as_i64())
            .then_with(|| b["plays"].as_i64().cmp(&a["plays"].as_i64()))
            .then_with(|| a["key"].as_str().cmp(&b["key"].as_str()))
    });
    v.truncate(5);
    v
}
fn breakdown(c: &Connection, f: &Filters) -> Out<Value> {
    let mut o = Map::new();
    for (key, col, flag) in [
        ("platform", "platform", false),
        ("reasonStart", "reason_start", false),
        ("reasonEnd", "reason_end", false),
        ("skipped", "skipped", true),
        ("shuffle", "shuffle", true),
        ("offline", "offline", true),
    ] {
        let mut rows=records(c,&format!("SELECT {col} key,count(*) count,count(CASE WHEN ms>0 THEN 1 END) plays,sum(CASE WHEN ms>=0 THEN ms END) ms FROM history{} GROUP BY {col} ORDER BY count DESC,{col} LIMIT 101",f.sql()),&f.args)?;
        for r in &mut rows {
            r["label"] = if r["key"].is_null() {
                json!("不明")
            } else if flag {
                json!(match r["key"].as_i64() {
                    Some(1) => "はい",
                    Some(0) => "いいえ",
                    _ => "不明",
                })
            } else {
                r["key"].clone()
            };
        }
        o.insert(key.to_string(), json!(rows));
    }
    Ok(Value::Object(o))
}
fn summary(s: &Value) -> Vec<Value> {
    vec![
        stat("再生時間", s["ms"].clone(), "ms"),
        stat("再生（0ms超）", s["plays"].clone(), "回"),
        stat("30秒以上", s["plays30"].clone(), "回"),
        stat("再生した日", s["days"].clone(), "日"),
        stat("再訪日数", s["revisits"].clone(), "日"),
        stat("履歴記録", s["events"].clone(), "件"),
        stat("0msの記録", s["zero"].clone(), "件"),
        stat("時間不明", s["missing"].clone(), "件"),
        stat("初回記録", s["firstAt"].clone(), ""),
        stat("直近記録", s["lastAt"].clone(), ""),
        stat("集計元", s["sourceLabel"].clone(), ""),
    ]
}
fn links_from_row(row: &Value, track: Option<&Target>, names: bool) -> Map<String, Value> {
    let mut links = Map::new();
    if let Some(t) = track {
        links.insert("track".into(), t.link());
    }
    if names {
        if let Some(t) = field_target(row, "artist") {
            links.insert("artist".into(), t.link());
        }
        if let Some(t) = field_target(row, "album") {
            links.insert("album".into(), t.link());
        }
    }
    links
}
fn event_links(row: &mut Value) {
    let t = track_from_row(row, true, true);
    let mut links = links_from_row(row, t.as_ref(), true);
    if let Some(id) = row["id"].as_i64().filter(|id| *id > 0) {
        // Opening from an event must preserve that exact event, not just its recording identity.
        let mut opts = json!({"eventId":id});
        if let Some(uri) = t.as_ref().and_then(Target::uri) {
            opts["uri"] = json!(uri);
        }
        let link = json!({"view":"track_detail","opts":opts});
        row["detailKey"] = link.clone();
        links.insert("track".into(), link);
        row["recordKey"] = json!({"view":"play_detail","opts":{"id":id}});
    } else if let Some(t) = t {
        row["detailKey"] = t.link();
    }
    if !links.is_empty() {
        row["links"] = Value::Object(links);
    }
    if row["media"] == "music" && row["artworkKey"].is_null() {
        if let Some(uri) = row["uri"]
            .as_str()
            .filter(|u| valid_uri(u) && u.starts_with("spotify:track:"))
        {
            row["artworkKey"] = json!({"track":uri});
        }
    }
}
fn attach_group(row: &mut Value, group: &str) {
    let target = if group == "track" {
        track_from_row(row, true, false)
    } else {
        field_target(row, group)
    };
    if let Some(t) = target {
        // URI groups may contain aliases. Never manufacture a name pair from independent MIN values.
        let mut links = links_from_row(
            row,
            if group == "track" { Some(&t) } else { None },
            group != "track" || t.uri().is_none(),
        );
        links.insert(group.to_owned(), t.link());
        row["detailKey"] = t.link();
        row["links"] = Value::Object(links);
        if row["media"] == "music" && row["artworkKey"].is_null() {
            if let Some(uri) = t.uri().filter(|u| u.starts_with("spotify:track:")) {
                row["artworkKey"] = json!({"track":uri});
            }
        }
    }
}
fn groups(c: &Connection, f: &Filters, group: &str, limit: usize) -> Out<Vec<Value>> {
    let (key,fields,valid)=match group{
        "artist"=>(ARTIST_KEY,"min(artist) title,min(artist) artist,NULL album,NULL uri","nullif(artist,'') IS NOT NULL"),
        "album"=>(ALBUM_KEY,"min(album) title,min(artist) artist,min(album) album,NULL uri","nullif(album,'') IS NOT NULL"),
        _=>(TRACK_KEY,"min(nullif(title,'')) title,min(nullif(artist,'')) artist,min(nullif(album,'')) album,min(nullif(uri,'')) uri","(nullif(uri,'') IS NOT NULL OR nullif(title,'') IS NOT NULL)")
    };
    let sql=format!("SELECT {key} entity,{fields},CASE WHEN min(media)=max(media) THEN min(media) END media,max(id) representativeId,count(DISTINCT printf('%Q|%Q|%Q',title,artist,album)) metadataVariants,count(*) plays,count(CASE WHEN ms>=30000 THEN 1 END) plays30,sum(ms) ms,count(DISTINCT date(ts,'unixepoch','+9 hours')) days FROM history{} {} ms>0 AND {valid} GROUP BY entity ORDER BY ms DESC,plays DESC,entity LIMIT {limit}",f.sql(),if f.terms.is_empty(){"WHERE"}else{"AND"});
    let mut rows = records(c, &sql, &f.args)?;
    for row in &mut rows {
        if group == "track" {
            super::representative(c, row)?;
        } else if let Some(m) = row.as_object_mut() {
            m.remove("representativeId");
            m.remove("metadataVariants");
        }
        attach_group(row, group);
    }
    Ok(rows)
}
fn subject(c: &Connection, t: &Target, selected: Option<&Value>) -> Out<Value> {
    let mut f = Filters::default();
    t.filter(&mut f);
    let actual = if let Some(s) = selected {
        Some(s.clone())
    } else {
        records(c,&format!("SELECT {EVENT_SQL} FROM history{} ORDER BY (title IS NOT NULL)+(artist IS NOT NULL)+(album IS NOT NULL) DESC,ts DESC,id DESC LIMIT 1",f.sql()),&f.args)?.into_iter().next()
    };
    let mut row = actual.unwrap_or_else(|| json!({}));
    if row.as_object().is_some_and(|r| r.is_empty()) {
        if let Some(uri) = t.uri() {
            let mut candidates = vec![];
            if table(c, "saved")? {
                candidates.extend(records(c,"SELECT 'saved' source,uri,title,artist,album FROM saved WHERE uri=?1 ORDER BY (title IS NOT NULL)+(artist IS NOT NULL)+(album IS NOT NULL) DESC,rowid LIMIT 1",&[uri.to_owned().into()])?);
            }
            if candidates.is_empty() && table(c, "playlist_items")? {
                candidates.extend(records(c,"SELECT 'playlist' source,uri,title,artist,album FROM playlist_items WHERE uri=?1 ORDER BY (title IS NOT NULL)+(artist IS NOT NULL)+(album IS NOT NULL) DESC,rowid LIMIT 1",&[uri.to_owned().into()])?);
            }
            row = candidates.into_iter().next().unwrap_or_else(|| json!({}));
            row["uri"] = json!(uri);
            row["media"] = json!(uri_media(uri));
        }
    }
    let metadata_source = row["source"].clone();
    match t {
        Target::Artist { media, artist } => {
            row = json!({"media":media,"title":artist,"artist":artist,"album":null,"uri":null});
        }
        Target::Album {
            media,
            artist,
            album,
        } => {
            row = json!({"media":media,"title":album,"artist":artist,"album":album,"uri":null});
        }
        Target::Fields {
            media,
            title,
            artist,
            album,
        } => {
            row = json!({"media":media,"title":title,"artist":artist,"album":album,"uri":null});
        }
        _ => {}
    }
    let kind = t.identity();
    let is_track = matches!(t, Target::Uri(_) | Target::Fields { .. } | Target::Event(_));
    let mut links = links_from_row(&row, if is_track { Some(t) } else { None }, true);
    if kind == "artist" {
        links.insert("artist".into(), t.link());
    }
    if kind == "album" {
        links.insert("album".into(), t.link());
    }
    let evidence = match kind {
        "uri" => "同一の正規Spotify URI",
        "fields" => "URIなし・種類/作品名/名義/盤名の完全一致（同一録音保証なし）",
        "event" => "指定した履歴1件のみ",
        "artist" => "種類と名義の完全一致（アーティストID未照合）",
        _ => "種類・名義・盤名の完全一致（アルバムID未照合）",
    };
    let mut result = json!({"title":row["title"],"artist":row["artist"],"album":row["album"],"media":row["media"],"uri":row["uri"],"identity":kind,"evidence":evidence,"metadataSource":metadata_source,"links":links,"detailKey":t.link()});
    if row["media"] == "music" {
        if let Some(uri) = t.uri().filter(|u| u.starts_with("spotify:track:")) {
            result["artworkKey"] = json!({"track":uri});
        }
    }
    Ok(result)
}
fn official(c: &Connection, uri: Option<&str>) -> Out<Vec<Value>> {
    if let Some(uri) = uri {
        if table(c, "wrapped")? {
            return records(c,"SELECT year,metric,rank,value FROM wrapped WHERE uri=?1 AND metric IN ('top_track','top_track_ms') ORDER BY year DESC,metric,rank LIMIT 200",&[uri.to_owned().into()]);
        }
    }
    Ok(vec![])
}
pub(super) fn query(c: &Connection, view: &str, o: &Value) -> Out<Value> {
    if view == "play_detail" {
        let id = integer(o, "id")?
            .or(integer(o, "eventId")?)
            .ok_or_else(|| "履歴番号が必要です。".to_owned())?;
        let mut record = event(c, id)?;
        if let Some(r) = record.as_mut() {
            event_links(r);
        }
        let t = record.as_ref().and_then(|r| track_from_row(r, true, true));
        let mut f = Filters::default();
        Target::Event(id).filter(&mut f);
        let s = stats(c, &f)?;
        let rows: Vec<_> = record.iter().cloned().collect();
        return Ok(
            json!({"view":view,"event":record,"target":t.map(|t|t.link()),"summary":summary(&s),"columns":cols(EVENT_COLUMNS),"rows":rows,"total":rows.len(),"offset":0,"limit":1,"note":format!("{BASE_NOTE} 指定した主履歴の記録だけを表示します。")}),
        );
    }
    let (target, mut selected) = parse_target(c, view, o)?;
    if let Some(r) = selected.as_mut() {
        event_links(r);
    }
    let mut whole = Filters::default();
    target.filter(&mut whole);
    let mut scope = Filters::history(o, false)?;
    target.filter(&mut scope);
    let mut page_filter = Filters::history(o, true)?;
    target.filter(&mut page_filter);
    // An originating day-drill record search is part of the selected cohort.
    // The dialog's ordinary q still filters only its record table.
    if let Some(q) = sval(o, "scopeQ")? {
        let fixed = json!({"q":q});
        scope.search(&fixed, &["title", "artist", "album", "uri"])?;
        page_filter.search(&fixed, &["title", "artist", "album", "uri"])?;
    }
    let mut lifetime = stats(c, &whole)?;
    add_account(c, target.uri(), &mut lifetime)?;
    let mut scoped = stats(c, &scope)?;
    scoped["saved"] = lifetime["saved"].clone();
    scoped["playlistCount"] = lifetime["playlistCount"].clone();
    let subject = subject(c, &target, selected.as_ref())?;
    let months = series(c, &scope, true)?;
    let years = series(c, &scope, false)?;
    let p = Page::new(o)?;
    let order = match choice(o, "sort", &["newest", "oldest", "longest"], "newest")? {
        "oldest" => "ts ASC,id ASC",
        "longest" => "(ms IS NULL OR ms<0),ms DESC,ts DESC,id DESC",
        _ => "ts DESC,id DESC",
    };
    let total = cell(
        c,
        &format!("SELECT count(*) FROM history{}", page_filter.sql()),
        &page_filter.args,
    )?;
    let mut rows = records(
        c,
        &format!(
            "SELECT {EVENT_SQL} FROM history{} ORDER BY {order}{}",
            page_filter.sql(),
            p.suffix()
        ),
        &page_filter.args,
    )?;
    for row in &mut rows {
        event_links(row);
    }
    let related = json!({"tracks":groups(c,&scope,"track",10)?,"artists":groups(c,&scope,"artist",10)?,"albums":groups(c,&scope,"album",10)?});
    let mut result = json!({"view":view,"target":target.link(),"subject":subject,"selectedEvent":selected,"stats":scoped,"lifetimeStats":lifetime,
        "selection":{"from":o["from"],"to":o["to"],"media":o["media"]},"monthly":months,"years":years,
        "topMonths":top(&months),"topYears":top(&years),"breakdown":breakdown(c,&scope)?,"related":related,
        "official":official(c,target.uri())?,"summary":summary(&scoped),"columns":cols(EVENT_COLUMNS),"rows":rows,
        "total":total,"offset":p.offset,"limit":p.limit,"note":format!("{BASE_NOTE} {DETAIL_NOTE} 保存・プレイリストは通常データ取込時点の記載状況（いいえは取込資料に一致なし）、公式Wrappedは別資料です。")});
    // Existing selections are byte-compatible when no explicit time range is supplied.
    if !o["fromAt"].is_null() {
        result["selection"]["fromAt"] = o["fromAt"].clone();
        result["selection"]["toAtExclusive"] = o["toAtExclusive"].clone();
    }
    if let Some(q) = sval(o, "scopeQ")? {
        result["selection"]["scopeQ"] = json!(q);
    }
    Ok(result)
}
fn scope_for(c: &Connection, view: &str, o: &Value, result: &Value) -> Out<Option<Filters>> {
    if view == "timeline" {
        if result["range"].is_null() {
            return Ok(None);
        }
        let mut f = Filters::history(o, true)?;
        let a = super::midnight_jst(required(&result["range"], "from")?.as_str())?;
        let b = super::midnight_jst(required(&result["range"], "to")?.as_str())? + 86400;
        let lo = f.arg(a);
        let hi = f.arg(b);
        f.terms.push(format!("ts>={lo}"));
        f.terms.push(format!("ts<{hi}"));
        Ok(Some(f))
    } else if view == "overview" {
        let _ = c;
        Ok(Some(Filters::history(o, true)?))
    } else {
        Ok(None)
    }
}
fn coverage_sources(c: &Connection, f: Option<&Filters>) -> Out<Vec<Value>> {
    let all=records(c,"SELECT source,count(*) events,datetime(min(ts),'unixepoch','+9 hours') firstAt,datetime(max(ts),'unixepoch','+9 hours') lastAt FROM plays WHERE source IN ('extended','account') GROUP BY source",&[])?;
    let selected = if let Some(f) = f {
        records(c,&format!("SELECT source,count(*) selectedEvents FROM plays{} {} source IN ('extended','account') GROUP BY source",f.sql(),if f.terms.is_empty(){"WHERE"}else{"AND"}),&f.args)?
    } else {
        vec![]
    };
    let counts = selected
        .into_iter()
        .filter_map(|r| {
            Some((
                r["source"].as_str()?.to_owned(),
                r["selectedEvents"].as_i64()?,
            ))
        })
        .collect::<BTreeMap<_, _>>();
    let mut rows = vec![];
    for mut r in all {
        let s = r["source"].as_str().unwrap_or("");
        r["selectedEvents"] = json!(counts.get(s).copied().unwrap_or(0));
        rows.push(r);
    }
    rows.sort_by_key(|r| r["source"] != "extended");
    Ok(rows)
}
fn saved_batch(c: &Connection, rows: &[Value]) -> Out<BTreeSet<String>> {
    let ids: BTreeSet<_> = rows
        .iter()
        .filter_map(|r| r["uri"].as_str())
        .filter(|s| valid_uri(s))
        .collect();
    if ids.is_empty() {
        return Ok(BTreeSet::new());
    }
    let slots = (1..=ids.len())
        .map(|n| format!("?{n}"))
        .collect::<Vec<_>>()
        .join(",");
    let mut s = c
        .prepare(&format!(
            "SELECT DISTINCT uri FROM saved WHERE uri IN ({slots})"
        ))
        .map_err(err)?;
    let rs = s
        .query_map(params_from_iter(ids), |r| r.get(0))
        .map_err(err)?;
    rs.collect::<rusqlite::Result<BTreeSet<String>>>()
        .map_err(err)
}
pub(super) fn augment(c: &Connection, view: &str, o: &Value, result: &mut Value) -> Out<()> {
    if matches!(view, "overview" | "timeline") {
        let f = scope_for(c, view, o, result)?;
        let (track, artist) = if let Some(f) = f.as_ref() {
            (
                groups(c, f, "track", 1)?.into_iter().next(),
                groups(c, f, "artist", 1)?.into_iter().next(),
            )
        } else {
            (None, None)
        };
        result["topTrack"] = json!(track);
        result["topArtist"] = json!(artist);
        result["coverageSources"] = json!(coverage_sources(c, f.as_ref())?);
        return Ok(());
    }
    if !matches!(
        view,
        "history" | "rankings" | "library" | "playlists" | "wrapped" | "discovery"
    ) {
        return Ok(());
    }
    let Some(rows) = result["rows"].as_array_mut() else {
        return Ok(());
    };
    if view == "rankings" {
        let group = o["group"].as_str().unwrap_or("track");
        let account = has_account(c)?;
        let saved = if account && group == "track" {
            saved_batch(c, rows)?
        } else {
            BTreeSet::new()
        };
        for row in rows.iter_mut() {
            if row["media"].is_null() {
                if let Some(m) = row["artworkMedia"]
                    .as_str()
                    .or_else(|| row["detailMedia"].as_str())
                {
                    row["media"] = json!(m);
                }
            }
            attach_group(row, group);
            row["saved"] = if account && group == "track" {
                row["uri"]
                    .as_str()
                    .filter(|u| valid_uri(u))
                    .map(|u| json!(saved.contains(u)))
                    .unwrap_or(Value::Null)
            } else {
                Value::Null
            };
        }
        // Add to the existing column list once, without altering the underlying aggregation.
        if let Some(columns) = result["columns"].as_array_mut() {
            if !columns.iter().any(|c| c["key"] == "plays30") {
                columns.push(json!({"key":"plays30","label":"30秒以上","format":"number"}));
            }
            if group == "track" && !columns.iter().any(|c| c["key"] == "saved") {
                columns.push(json!({"key":"saved","label":"保存","format":"boolean"}));
            }
        }
        return Ok(());
    }
    for row in rows {
        if view == "history" {
            event_links(row);
            continue;
        }
        let mut r = row.clone();
        if r["media"].is_null() {
            let m = if view == "library" {
                match r["kind"].as_str() {
                    Some("track" | "artist" | "album") => Some("music"),
                    Some("episode" | "show") => Some("podcast"),
                    _ => None,
                }
            } else {
                r["uri"].as_str().and_then(uri_media)
            };
            if let Some(m) = m {
                r["media"] = json!(m);
            }
        }
        let t = match view {
            "library" => match r["kind"].as_str() {
                Some("artist") => field_target(&r, "artist"),
                Some("album") => field_target(&r, "album"),
                Some("track" | "episode") => track_from_row(&r, false, false),
                _ => None,
            },
            "playlists" | "discovery" => track_from_row(&r, false, false),
            "wrapped" if matches!(r["metric"].as_str(), Some("top_track" | "top_track_ms")) => {
                track_from_row(&r, false, false)
            }
            _ => None,
        };
        if let Some(t) = t {
            let mut links = links_from_row(
                &r,
                if matches!(&t, Target::Uri(_)) {
                    Some(&t)
                } else {
                    None
                },
                matches!(view, "library" | "playlists"),
            );
            links.insert(
                match t.identity() {
                    "artist" => "artist",
                    "album" => "album",
                    _ => "track",
                }
                .to_owned(),
                t.link(),
            );
            row["detailKey"] = t.link();
            row["links"] = Value::Object(links);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
