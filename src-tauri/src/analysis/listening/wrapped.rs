//! Annual review: official exported facts, explicit personal supplements,
//! and independently computed JST calendar-year history are separate sections.
use super::{integer, records, Out, Page};
use crate::ingest::wrapped_notes;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

fn uri(s: &str, kind: &str) -> bool {
    let p = format!("spotify:{kind}:");
    s.strip_prefix(&p)
        .is_some_and(|id| id.len() == 22 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
}
fn field(v: &Value, k: &str) -> Option<String> {
    v[k].as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
        .map(str::to_owned)
}
fn f(s: &str) -> Value {
    json!(s)
}
fn stat(key: &str, label: &str, value: Value, unit: &str) -> Value {
    json!({"key":key,"label":label,"value":value,"unit":unit})
}
const OFFICIAL_STATS: &[(&str, &str, &str)] = &[
    ("total_ms", "再生時間", "ms"),
    ("listening_minutes", "記録された再生分数", "分"),
    ("unique_tracks", "聴いた曲数", "曲"),
    ("unique_artists", "聴いたアーティスト数", "組"),
    ("total_genres", "聴いたジャンル数", "種"),
    ("completed_albums", "完聴したアルバム数", "枚"),
    ("top_artist_ms", "トップアーティスト再生時間", "ms"),
    ("listening_days", "再生日数", "日"),
    ("streak_days", "連続再生日数", "日"),
    ("discovered_artists", "発見アーティスト数", "組"),
    ("listening_era_start", "リスニング年代の開始年", "年"),
    ("top_artist_fan_indicator", "上位ファン指標（提供原値）", ""),
    ("club_indicator", "クラブ指標（提供原値）", ""),
    ("top_album_time", "トップアルバム再生指標（提供原値）", ""),
    ("artist_race_count", "アーティストレースの人数", "組"),
    ("avg_popularity", "平均人気指標（提供原値）", ""),
    ("multilingual_score", "多言語指標（提供原値）", ""),
    ("avg_tempo", "平均テンポ指標（提供原値）", ""),
    ("explicit_indicator", "Explicit指標（提供原値）", ""),
    ("chaos_score", "変化指標（提供原値）", ""),
    ("night_indicator", "夜間再生指標（提供原値）", ""),
    (
        "top_artist_indicator",
        "トップアーティスト指標（提供原値）",
        "",
    ),
    ("chill_indicator", "Chill指標（提供原値）", ""),
    ("party_indicator", "Party指標（提供原値）", ""),
];

#[derive(Default)]
struct Names {
    names: BTreeSet<String>,
    artists: BTreeSet<String>,
    albums: BTreeSet<String>,
}
impl Names {
    fn single(a: &BTreeSet<String>) -> Option<String> {
        if a.len() == 1 {
            a.iter().next().cloned()
        } else {
            None
        }
    }
}
fn exact_names(c: &Connection, id: &str, kind: &str) -> Out<Names> {
    let mut out = Names::default();
    if !uri(id, kind) {
        return Ok(out);
    }
    // Do not turn an artist/album name found in playback into an ID.
    // Only records carrying that exact entity URI may supply its name.
    let sql=match kind {
 "track"=>"SELECT title name,artist,album FROM plays WHERE uri=?1 UNION ALL SELECT title,artist,album FROM saved WHERE uri=?1 AND kind='track' UNION ALL SELECT title,artist,album FROM playlist_items WHERE uri=?1",
 "artist"=>"SELECT coalesce(nullif(title,''),artist) name,NULL artist,NULL album FROM saved WHERE uri=?1 AND kind='artist'",
 "album"=>"SELECT coalesce(nullif(album,''),title) name,artist,NULL album FROM saved WHERE uri=?1 AND kind='album'",
 _=>return Ok(out)
 };
    let q=format!("WITH candidates AS ({sql}) SELECT CASE WHEN count(DISTINCT nullif(name,''))=1 THEN min(nullif(name,'')) END name,CASE WHEN count(DISTINCT nullif(artist,''))=1 THEN min(nullif(artist,'')) END artist,CASE WHEN count(DISTINCT nullif(album,''))=1 THEN min(nullif(album,'')) END album FROM candidates");
    let row = records(c, &q, &[id.to_owned().into()])?.remove(0);
    if let Some(s) = field(&row, "name") {
        out.names.insert(s);
    }
    if let Some(s) = field(&row, "artist") {
        out.artists.insert(s);
    }
    if let Some(s) = field(&row, "album") {
        out.albums.insert(s);
    }
    Ok(out)
}
fn rank_row(c: &Connection, raw: &Value, kind: &str, personal: &[Value], ms: Value) -> Out<Value> {
    let rank = raw["rank"].as_i64().unwrap_or(0);
    let id = field(raw, "uri").filter(|s| uri(s, kind)).or_else(|| {
        if kind == "concept" {
            field(raw, "label").filter(|s| uri(s, "concept"))
        } else {
            None
        }
    });
    let official_label = field(raw, "label")
        .filter(|s| !s.starts_with("spotify:") && !s.chars().all(|x| x.is_ascii_digit()));
    let names = if let Some(id) = id.as_deref() {
        exact_names(c, id, kind)?
    } else {
        Names::default()
    };
    let local_name = Names::single(&names.names);
    let category = raw["metric"].as_str().unwrap_or("");
    let personal_name = personal
        .iter()
        .find(|n| {
            n["category"] == category
                && n["rank"].as_i64() == Some(rank)
                && (id.as_deref().is_some()
                    && if kind == "concept" {
                        n["anchorUri"].as_str() == id.as_deref()
                    } else {
                        n["uri"].as_str() == id.as_deref()
                    })
        })
        .and_then(|n| field(n, "label"));
    let (name, source) = if official_label.is_some() {
        (official_label, "official")
    } else if local_name.is_some() {
        (local_name, "local")
    } else if personal_name.is_some() {
        (personal_name, "personal")
    } else if id.is_some() {
        (None, "identifier")
    } else {
        (None, "unknown")
    };
    let link = if kind == "concept" { None } else { id.clone() };
    let key = match kind {
        "track" => link.as_ref().map(|u| json!({"track":u})),
        "album" => link.as_ref().map(|u| json!({"album":u})),
        _ => None,
    };
    Ok(
        json!({"rank":rank,"name":name,"uri":link,"identifier":id,"artist":Names::single(&names.artists),"album":Names::single(&names.albums),"value":raw["value"],"ms":ms,"source":source,"artworkKey":key}),
    )
}
/// Public 2025 vocabulary only. No private code-to-name guesses, no
/// translation of unknown codes, and no borrowing another year's taxonomy.
fn public_identity(year: i64, category: &str, raw: &str) -> Option<(&'static str, &'static str)> {
    if year != 2025 {
        return None;
    }
    let normalize = |s: &str| -> Option<String> {
        if s.is_empty()
            || !s
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'_' | b'-'))
        {
            return None;
        }
        Some(
            s.bytes()
                .filter(|b| b.is_ascii_alphanumeric())
                .map(|b| b.to_ascii_lowercase() as char)
                .collect(),
        )
    };
    let token = normalize(raw)?;
    let (names, url): (&[&str], &str) = match category {
        "club" => (
            &[
                "Full Charge Crew",
                "Cosmic Stereo Club",
                "Soft Hearts Club",
                "Cloud State",
                "Grit Collective",
                "Club Serotonin",
            ],
            "https://newsroom.spotify.com/2025-wrapped/",
        ),
        "role" => (
            &[
                "Leader",
                "Scout",
                "Archivist",
                "Curator",
                "Collector",
                "Recruiter",
                "Loyalist",
                "Supporter",
                "Broadcaster",
                "Specialist",
            ],
            "https://newsroom.spotify.com/2025-12-03/wrapped-clubs-overview/",
        ),
        _ => return None,
    };
    names
        .iter()
        .copied()
        .find(|n| normalize(n).as_deref() == Some(token.as_str()))
        .map(|n| (n, url))
}
fn official(c: &Connection, year: i64, personal: &[Value]) -> Out<Value> {
    let raw=records(c,"SELECT metric,rank,uri,label,value FROM wrapped WHERE year=? ORDER BY metric,rank,rowid LIMIT 4000",&[year.into()])?;
    let mut stats = Vec::new();
    let mut identities = Vec::new();
    let mut tracks = Vec::new();
    let mut artists = Vec::new();
    let mut albums = Vec::new();
    let mut genres = Vec::new();
    let mut monthly = Vec::new();
    let mut times = BTreeMap::new();
    for r in &raw {
        if r["metric"] == "top_track_ms" {
            times.insert(
                (r["rank"].as_i64(), r["uri"].as_str().map(str::to_owned)),
                r["value"].clone(),
            );
        }
    }
    for &(code, label, unit) in OFFICIAL_STATS {
        if let Some(r) = raw
            .iter()
            .find(|r| r["metric"] == code && !r["value"].is_null())
        {
            stats.push(stat(code, label, r["value"].clone(), unit));
        }
    }
    for r in &raw {
        let Some(m) = r["metric"].as_str() else {
            continue;
        };
        match m {
            "top_track" => {
                let ms = times
                    .get(&(r["rank"].as_i64(), r["uri"].as_str().map(str::to_owned)))
                    .cloned()
                    .unwrap_or(Value::Null);
                tracks.push(rank_row(c, r, "track", personal, ms)?);
            }
            "top_artist" => artists.push(rank_row(c, r, "artist", personal, Value::Null)?),
            "top_album" => albums.push(rank_row(c, r, "album", personal, Value::Null)?),
            "top_genre" => {
                let mut card = rank_row(c, r, "concept", personal, Value::Null)?;
                if card["name"].is_null() {
                    let present=c.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='wrapped_concepts' AND type='table')",[],|row|row.get::<_,bool>(0)).map_err(super::err)?;
                    if present {
                        if let Some(id) = card["identifier"].as_str() {
                            let candidate=records(c,"SELECT CASE WHEN count(DISTINCT term)=1 THEN min(term) END term FROM wrapped_concepts WHERE year=?1 AND uri=?2",&[year.into(),id.to_owned().into()])?.remove(0);
                            if let Some(term) = field(&candidate, "term") {
                                card["nameCandidate"] = json!(term);
                                card["candidateEvidence"]=json!("同年度Daylistで同一概念IDに対応する一意の語彙（公式ジャンル名とは未確認）");
                            }
                        }
                    }
                }
                genres.push(card);
            }
            "club" | "role" | "decade_phase" => {
                if let Some(value) = field(r, "label") {
                    let label = match m {
                        "club" => "クラブ",
                        "role" => "役割",
                        _ => "年代の区分",
                    };
                    if let Some((public, url)) = public_identity(year, m, &value) {
                        identities.push(json!({"category":m,"label":label,"value":public,"rawCode":value,"source":"official","nameEvidence":"提供コードとSpotifyの公開名称が大小・区切りを除いて完全一致","evidenceUrl":url}));
                    } else {
                        identities.push(json!({"category":m,"label":format!("{label}（提供コード・名称未確認）"),"value":value,"rawCode":value,"source":"official","nameEvidence":"名称未確認の提供原値"}));
                    }
                }
            }
            "listening_age" => {
                if let Some(v) = r["value"].as_f64() {
                    identities.push(json!({"category":m,"label":"リスニング年齢","value":format!("{v:.0}歳"),"valueKey":"data.wrapped.listening_age_value","valueParams":{"age":format!("{v:.0}")},"source":"official"}));
                }
            }
            _ if m.starts_with("artist_month_") => {
                if let Some(month) = m
                    .strip_prefix("artist_month_")
                    .and_then(|x| x.parse::<u8>().ok())
                    .filter(|x| (1..=12).contains(x))
                {
                    let mut card = rank_row(c, r, "artist", personal, Value::Null)?;
                    card["month"] = f(&format!("{year}-{month:02}"));
                    monthly.push(card);
                }
            }
            _ => {}
        }
    }
    let missing_genre = genres.iter().filter(|g| g["name"].is_null()).count();
    let enriched = raw.iter().any(|r| {
        matches!(
            r["metric"].as_str(),
            Some("club" | "role" | "listening_age" | "artist_race_count" | "listening_minutes")
        )
    });
    Ok(
        json!({"available":!raw.is_empty(),"stats":stats,"ranks":{"tracks":tracks,"artists":artists,"albums":albums,"genres":genres},
  "identity":identities,"monthlyArtists":monthly,"missingGenreNames":missing_genre,"extendedFieldsPresent":enriched,
  "coverageNote":if raw.is_empty(){"この年のSpotify公式Wrappedデータは取り込まれていません。下の履歴集計と本人補足は別資料です。"}else{"Spotifyの年次提供データです。集計期間・定義が暦年の履歴と異なる場合があります。原本の識別コードは名称として扱いません。"} }),
    )
}
fn bounds(year: i64) -> Out<(i64, i64)> {
    Ok((
        super::midnight_jst(&format!("{year:04}-01-01"))?,
        super::midnight_jst(&format!("{:04}-01-01", year + 1))?,
    ))
}
const MUSIC: &str = " FROM history WHERE ts>=?1 AND ts<?2 AND media='music' AND ms>0 ";
const TRACKS:&str="WITH groups AS(SELECT CASE WHEN length(uri)=36 AND substr(uri,1,14)='spotify:track:' AND substr(uri,15) NOT GLOB '*[^A-Za-z0-9]*' THEN uri END tid,
 CASE WHEN nullif(uri,'') IS NULL THEN title END name_key,CASE WHEN nullif(uri,'') IS NULL THEN artist END artist_key,CASE WHEN nullif(uri,'') IS NULL THEN album END album_key,
 CASE WHEN count(DISTINCT nullif(title,''))=1 THEN min(nullif(title,'')) END name,
 CASE WHEN count(DISTINCT nullif(artist,''))=1 THEN min(nullif(artist,'')) END artist,
 CASE WHEN count(DISTINCT nullif(album,''))=1 THEN min(nullif(album,'')) END album,
 sum(ms) ms,count(*) plays FROM history WHERE ts>=?1 AND ts<?2 AND media='music' AND ms>0 AND ((length(uri)=36 AND substr(uri,1,14)='spotify:track:' AND substr(uri,15) NOT GLOB '*[^A-Za-z0-9]*') OR (nullif(uri,'') IS NULL AND nullif(title,'') IS NOT NULL))
 GROUP BY tid,name_key,artist_key,album_key) ";
fn local_stats(c: &Connection, year: i64) -> Out<(Vec<Value>, Value, Vec<Value>)> {
    let (lo, hi) = bounds(year)?;
    let arg = [lo.into(), hi.into()];
    let t = records(
        c,
        "SELECT min(ts) earliest,max(ts) latest,min(source) source,count(*) events,
 count(CASE WHEN ms>0 THEN 1 END) plays,sum(CASE WHEN ms>=0 THEN ms END) ms,
 sum(CASE WHEN media='music' AND ms>=0 THEN ms END) music_ms,
 count(CASE WHEN ms=0 THEN 1 END) zero,count(CASE WHEN ms IS NULL THEN 1 END) missing,
 count(DISTINCT CASE WHEN ms>0 THEN date(ts,'unixepoch','+9 hours') END) days
 FROM history WHERE ts>=?1 AND ts<?2",
        &arg,
    )?
    .remove(0);
    let months = records(
        c,
        "SELECT strftime('%Y-%m',ts,'unixepoch','+9 hours') month,
 sum(CASE WHEN ms>=0 THEN ms END) ms,count(CASE WHEN ms>0 THEN 1 END) plays
 FROM history WHERE ts>=?1 AND ts<?2 GROUP BY month ORDER BY month",
        &arg,
    )?;
    let days=records(c,"SELECT DISTINCT date(ts,'unixepoch','+9 hours') day FROM history WHERE ts>=?1 AND ts<?2 AND ms>0 ORDER BY day",&arg)?;
    let mut streak = 0i64;
    let mut current = 0;
    let mut prev = None;
    for d in &days {
        if let Some(day) = d["day"].as_str() {
            let t = super::midnight_jst(day)?;
            current = if prev == Some(t - 86400) {
                current + 1
            } else {
                1
            };
            streak = streak.max(current);
            prev = Some(t);
        }
    }
    let music=records(c,&format!("SELECT count(DISTINCT nullif(artist,'')) artists,count(DISTINCT CASE WHEN uri LIKE 'spotify:track:%' THEN uri END) ids{MUSIC}"),&arg)?.remove(0);
    let unique = records(
        c,
        &format!("{TRACKS} SELECT count(*) tracks FROM groups"),
        &arg,
    )?
    .remove(0);
    let stats = vec![
        stat("total_ms", "記録された再生時間", t["ms"].clone(), "ms"),
        stat("music_ms", "音楽の再生時間", t["music_ms"].clone(), "ms"),
        stat("plays", "正の再生時間の記録", t["plays"].clone(), "件"),
        stat("days", "聴いた日数", t["days"].clone(), "日"),
        stat("streak_days", "最長連続再生日数", json!(streak), "日"),
        stat(
            "unique_tracks",
            "確認できる曲の数",
            unique["tracks"].clone(),
            "曲",
        ),
        stat("uri_tracks", "曲IDがある曲数", music["ids"].clone(), "曲"),
        stat(
            "artist_names",
            "確認できる名義の数",
            music["artists"].clone(),
            "組",
        ),
        stat("events", "全記録件数", t["events"].clone(), "件"),
        stat("missing", "再生時間の欠測", t["missing"].clone(), "件"),
        stat("zero", "0msの記録", t["zero"].clone(), "件"),
    ];
    Ok((stats, t, months))
}
fn local(c: &Connection, year: i64) -> Out<Value> {
    let (stats, t, months) = local_stats(c, year)?;
    let (lo, hi) = bounds(year)?;
    let arg = [lo.into(), hi.into()];
    let mut tracks=records(c,&format!("{TRACKS} SELECT tid uri,name,artist,album,ms,plays FROM groups ORDER BY ms DESC,plays DESC,tid,name,artist,album LIMIT 10"),&arg)?;
    let mut artists=records(c,&format!("SELECT artist name,sum(ms) ms,count(*) plays{MUSIC} AND nullif(artist,'') IS NOT NULL GROUP BY artist ORDER BY ms DESC,plays DESC,artist LIMIT 10"),&arg)?;
    let mut albums=records(c,&format!("SELECT album name,artist,sum(ms) ms,count(*) plays{MUSIC} AND nullif(album,'') IS NOT NULL AND nullif(artist,'') IS NOT NULL GROUP BY artist,album ORDER BY ms DESC,plays DESC,artist,album LIMIT 10"),&arg)?;
    for (i, r) in tracks.iter_mut().enumerate() {
        r["rank"] = json!(i + 1);
        r["source"] = f("history");
        let id = field(r, "uri").filter(|x| uri(x, "track"));
        r["uri"] = json!(id);
        if let Some(id) = id {
            r["artworkKey"] = json!({"track":id});
            r["detailKey"] = json!({"view":"track_detail","opts":{"uri":id}});
        } else if field(r, "name").is_some()
            && (field(r, "artist").is_some() || field(r, "album").is_some())
        {
            r["detailKey"] = json!({"view":"track_detail","opts":{"media":"music","title":r["name"],"artist":r["artist"],"album":r["album"]}});
        }
    }
    for (i, r) in artists.iter_mut().enumerate() {
        r["rank"] = json!(i + 1);
        r["source"] = f("history");
        if let Some(name) = field(r, "name") {
            r["detailKey"] = json!({"view":"artist_detail","opts":{"media":"music","artist":name}});
        }
    }
    for (i, r) in albums.iter_mut().enumerate() {
        r["rank"] = json!(i + 1);
        r["source"] = f("history");
        if let (Some(artist), Some(album)) = (field(r, "artist"), field(r, "name")) {
            r["detailKey"] = json!({"view":"album_detail","opts":{"media":"music","artist":artist,"album":album}});
            if !crate::artwork::album_name_ambiguous(c, &artist, &album)? {
                r["artworkKey"] = json!({"artist":artist,"album":album});
            }
        }
    }
    let active_months = months
        .iter()
        .filter(|m| m["plays"].as_i64().unwrap_or(0) > 0)
        .count();
    let d = t["days"].as_i64().unwrap_or(0);
    let mut titles = Vec::new();
    if d >= 180 {
        titles.push(json!({"title":"日々のリスナー","titleKey":"data.wrapped.title.daily","reason":format!("再生時間が正の記録が{d}日あります。"),"reasonKey":"data.wrapped.title.daily_reason","reasonParams":{"days":d}}))
    }
    if active_months >= 10 {
        titles.push(json!({"title":"季節を越える音楽旅","titleKey":"data.wrapped.title.seasons","reason":format!("{active_months}か月に再生が記録されています。"),"reasonKey":"data.wrapped.title.seasons_reason","reasonParams":{"months":active_months}}))
    }
    let n = stats
        .iter()
        .find(|s| s["key"] == "unique_tracks")
        .and_then(|s| s["value"].as_i64())
        .unwrap_or(0);
    if n >= 500 {
        titles.push(json!({"title":"音楽の探検家","titleKey":"data.wrapped.title.explorer","reason":format!("曲IDまたは曲名で区別した{n}曲を聴いています。"),"reasonKey":"data.wrapped.title.explorer_reason","reasonParams":{"tracks":n}}))
    }
    if let Some(top) = tracks.first() {
        let a = top["ms"].as_f64().unwrap_or(0.0);
        let all = t["music_ms"].as_f64().unwrap_or(0.0);
        if all > 0.0 && a / all >= 0.1 && top["plays"].as_i64().unwrap_or(0) >= 5 {
            titles.push(json!({"title":"お気に入りリピーター","titleKey":"data.wrapped.title.repeater","reason":format!("最上位1曲が音楽再生時間の{:.1}%（履歴集計）です。",100.0*a/all),"reasonKey":"data.wrapped.title.repeater_reason","reasonParams":{"percent":format!("{:.1}",100.0*a/all)}}));
        }
    }
    let previous = if year > 1970 {
        let (s, pt, _) = local_stats(c, year - 1)?;
        if pt["events"].as_i64().unwrap_or(0) > 0 {
            Some(json!({"year":year-1,"stats":s}))
        } else {
            None
        }
    } else {
        None
    };
    Ok(
        json!({"source":t["source"],"earliest":t["earliest"],"latest":t["latest"],"stats":stats,"tracks":tracks,"artists":artists,"albums":albums,"months":months,
 "titles":titles,"previous":previous,"coverageNote":"取込済み主履歴の暦年（日本時間）。再生時間は欠測を0にせず、ランキングは音楽・正の再生時間のみ。曲IDのない曲は名義・曲名・盤名で区別します。公式Wrappedの順位・称号ではなく、観測された記録の集計です。"}),
    )
}
pub(super) fn query(c: &Connection, o: &Value, p: &Page) -> Out<Value> {
    let mut years=records(c,"SELECT year FROM (SELECT DISTINCT year FROM wrapped UNION SELECT DISTINCT cast(strftime('%Y',ts,'unixepoch','+9 hours') AS INTEGER) year FROM history) WHERE year BETWEEN 1970 AND 2200 ORDER BY year DESC",&[])?.into_iter().filter_map(|r|r["year"].as_i64()).collect::<BTreeSet<_>>();
    if wrapped_notes::exists(c)? {
        for r in records(
            c,
            "SELECT DISTINCT year FROM wrapped_notes WHERE year BETWEEN 1970 AND 2200",
            &[],
        )? {
            if let Some(y) = r["year"].as_i64() {
                years.insert(y);
            }
        }
    }
    use chrono::Datelike;
    let fallback = (chrono::Utc::now() + chrono::Duration::hours(9)).year() as i64;
    let year = integer(o, "year")?
        .or_else(|| years.iter().next_back().copied())
        .unwrap_or(fallback);
    if !(1970..=2200).contains(&year) {
        return Err("年の指定が不正です。".into());
    }
    years.insert(year);
    let notes = wrapped_notes::read(c, year)?;
    let mut result = super::wrapped(c, &json!({"year":year}), p)?;
    result["view"] = f("year_review");
    result["selectedYear"] = json!(year);
    result["years"] = json!(years.into_iter().rev().collect::<Vec<_>>());
    result["official"] = official(c, year, &notes)?;
    result["local"] = local(c, year)?;
    result["personal"] = json!(notes);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;
    #[test]
    fn exact_names_genre_recollection_and_jst_years_are_separate() {
        let c = Connection::open_in_memory().unwrap();
        crate::ingest::init(&c).unwrap();
        let t = "spotify:track:AAAAAAAAAAAAAAAAAAAAAA";
        let other = "spotify:track:BBBBBBBBBBBBBBBBBBBBBB";
        let a = "spotify:artist:CCCCCCCCCCCCCCCCCCCCCC";
        c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist,album) VALUES('extended',?1,1000,'music',?2,'Synthetic Song','Synthetic Artist','Synthetic Album')",params![super::super::midnight_jst("2025-01-01").unwrap(),t]).unwrap();
        c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist,album) VALUES('extended',?1,NULL,'music',?2,'Same Name','Unverified Artist','Another Album')",params![super::super::midnight_jst("2026-01-01").unwrap(),other]).unwrap();
        c.execute("INSERT INTO wrapped VALUES(2025,'top_track',1,?1,NULL,7),(2025,'top_artist',1,?2,NULL,NULL),(2025,'top_genre',1,NULL,'spotify:concept:DDDDDDDDDDDDDDDDDDDDDD',NULL),(2025,'total_ms',NULL,NULL,NULL,8000)",params![t,a]).unwrap();
        wrapped_notes::put(
            &c,
            2025,
            "top_genre",
            1,
            "Synthetic confirmed genre",
            None,
            None,
        )
        .unwrap();
        wrapped_notes::put(&c, 2026, "top_artist", 1, "Personal artist", None, None).unwrap();
        let o = json!({"year":2025});
        let r = query(&c, &o, &Page::new(&o).unwrap()).unwrap();
        assert_eq!(r["years"], json!([2026, 2025]));
        assert_eq!(
            r["official"]["ranks"]["tracks"][0]["name"],
            "Synthetic Song"
        );
        assert_eq!(r["official"]["ranks"]["tracks"][0]["uri"], t);
        assert_eq!(r["official"]["ranks"]["artists"][0]["name"], Value::Null);
        assert_eq!(r["official"]["ranks"]["artists"][0]["uri"], a);
        assert_eq!(
            r["official"]["ranks"]["genres"][0]["name"],
            "Synthetic confirmed genre"
        );
        assert_eq!(r["official"]["ranks"]["genres"][0]["source"], "personal");
        assert_eq!(r["official"]["ranks"]["genres"][0]["uri"], Value::Null);
        assert_eq!(r["official"]["stats"][0]["value"], 8000.0);
        assert_eq!(r["local"]["stats"][0]["value"], 1000);
        let o = json!({"year":2026});
        let r = query(&c, &o, &Page::new(&o).unwrap()).unwrap();
        assert_eq!(r["official"]["available"], false);
        assert_eq!(r["personal"][0]["label"], "Personal artist");
        assert_eq!(r["local"]["stats"][0]["value"], Value::Null);
        assert_eq!(r["local"]["previous"]["year"], 2025);
    }
}
#[cfg(test)]
#[test]
fn daylist_candidates_are_same_year_unambiguous_and_never_official_names() {
    let c = Connection::open_in_memory().unwrap();
    crate::ingest::init(&c).unwrap();
    c.execute_batch("CREATE TABLE IF NOT EXISTS wrapped_concepts(year INTEGER,uri TEXT,term TEXT,PRIMARY KEY(year,uri,term));").unwrap();
    let id = "spotify:concept:AAAAAAAAAAAAAAAAAAAAAA";
    c.execute(
        "INSERT INTO wrapped VALUES(2025,'top_genre',1,?1,NULL,NULL)",
        [id],
    )
    .unwrap();
    c.execute(
        "INSERT INTO wrapped_concepts VALUES(2026,?1,'Other year')",
        [id],
    )
    .unwrap();
    let x = official(&c, 2025, &[]).unwrap();
    assert!(x["ranks"]["genres"][0]["nameCandidate"].is_null());
    c.execute(
        "INSERT INTO wrapped_concepts VALUES(2025,?1,'Synthetic candidate')",
        [id],
    )
    .unwrap();
    let x = official(&c, 2025, &[]).unwrap();
    let g = &x["ranks"]["genres"][0];
    assert_eq!(g["nameCandidate"], "Synthetic candidate");
    assert_eq!(g["source"], "identifier");
    assert!(g["name"].is_null());
    c.execute(
        "INSERT INTO wrapped_concepts VALUES(2025,?1,'Conflicting candidate')",
        [id],
    )
    .unwrap();
    let x = official(&c, 2025, &[]).unwrap();
    assert!(x["ranks"]["genres"][0]["nameCandidate"].is_null());
}
#[cfg(test)]
#[test]
fn personal_genre_anchor_never_labels_changed_official_rank() {
    let c = Connection::open_in_memory().unwrap();
    crate::ingest::init(&c).unwrap();
    c.execute("INSERT INTO wrapped VALUES(2025,'top_genre',1,'spotify:concept:AAAAAAAAAAAAAAAAAAAAAA',NULL,NULL)",[]).unwrap();
    wrapped_notes::put(
        &c,
        2025,
        "top_genre",
        1,
        "Synthetic Personal Label",
        None,
        None,
    )
    .unwrap();
    let notes = wrapped_notes::read(&c, 2025).unwrap();
    assert_eq!(
        official(&c, 2025, &notes).unwrap()["ranks"]["genres"][0]["source"],
        "personal"
    );
    c.execute("UPDATE wrapped SET uri='spotify:concept:BBBBBBBBBBBBBBBBBBBBBB' WHERE year=2025 AND rank=1",[]).unwrap();
    let x = official(&c, 2025, &notes).unwrap();
    assert_eq!(x["ranks"]["genres"][0]["source"], "identifier");
    assert_eq!(x["ranks"]["genres"][0]["name"], Value::Null);
    assert_eq!(notes[0]["label"], "Synthetic Personal Label");
}
#[cfg(test)]
#[test]
fn published_2025_identity_vocabulary_only_matches_exact_codes() {
    assert_eq!(
        public_identity(2025, "club", "FULL_CHARGE_CREW").unwrap().0,
        "Full Charge Crew"
    );
    assert_eq!(
        public_identity(2025, "role", "SPECIALIST").unwrap().0,
        "Specialist"
    );
    assert!(public_identity(2026, "role", "SPECIALIST").is_none());
    assert!(public_identity(2025, "role", "SPECIALIST_2").is_none());
    assert!(public_identity(2025, "club", "Cloud").is_none());
    let c = Connection::open_in_memory().unwrap();
    crate::ingest::init(&c).unwrap();
    c.execute_batch("INSERT INTO wrapped VALUES(2025,'club',NULL,NULL,'FULL_CHARGE_CREW',NULL),(2025,'role',NULL,NULL,'SYNTHETIC_UNKNOWN',NULL);").unwrap();
    let x = official(&c, 2025, &[]).unwrap();
    let a = x["identity"].as_array().unwrap();
    let known = a.iter().find(|v| v["category"] == "club").unwrap();
    assert_eq!(known["value"], "Full Charge Crew");
    assert_eq!(known["rawCode"], "FULL_CHARGE_CREW");
    assert!(known["evidenceUrl"]
        .as_str()
        .unwrap()
        .starts_with("https://newsroom.spotify.com/"));
    let unknown = a.iter().find(|v| v["category"] == "role").unwrap();
    assert_eq!(unknown["value"], "SYNTHETIC_UNKNOWN");
    assert!(unknown["label"].as_str().unwrap().contains("名称未確認"));
}
