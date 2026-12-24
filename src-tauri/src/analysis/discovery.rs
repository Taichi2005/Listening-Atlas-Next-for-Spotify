//! Discovery never calls a catalog, and never treats a recommendation impression as a listen.
use super::technical::{bounds, columns, failure, localized, pagination, search, Answer};
use rusqlite::{params, Connection};
use serde_json::{json, Value};

// Only a normalized public track identity can appear here. No user, playlist, or device IDs.
const VALID:&str="length(uri)=36 AND substr(uri,1,14)='spotify:track:' AND substr(uri,15) NOT GLOB '*[^a-zA-Z0-9]*'";
const DAY: i64 = 86400;
const NOTE:&str="未記録は、このプロファイルの長期・通常履歴と補助再生ログに該当URIがないという意味です。0 ms・時間不明でも既記録から外しません。URIのない通常履歴で曲名・アーティスト名が一致すれば照合保留。異なるURIの録音は合算せず、推薦の掲載だけでは聴取扱いにしません。";
const RANK_NOTE:&str="保存+3、プレイリスト+2、推薦掲載回数（上限3点）、掲載チャンネル数（上限2点）、直近30日間に正の再生時間がある同アーティスト記録数（上限3点）。履歴の末尾を基準にし、同点はURI順。同じアーティストから2曲目を出す前に他の1曲目を表示します。";
const SQL_PREFIX:&str="
 WITH
 stream AS (
  SELECT uri,NULLIF(TRIM(title),'') title,NULLIF(TRIM(artist),'') artist,NULLIF(TRIM(album),'') album,1 saved,0 playlist,0 rec,NULL channel FROM saved
  UNION ALL SELECT uri,NULLIF(TRIM(title),''),NULLIF(TRIM(artist),''),NULLIF(TRIM(album),''),0,1,0,NULL FROM playlist_items
  UNION ALL SELECT uri,NULL,NULL,NULL,0,0,1,channel FROM recommendations
 ),
 entries AS MATERIALIZED (SELECT * FROM stream WHERE {valid}),
 variants AS MATERIALIZED (
    SELECT DISTINCT uri,title,artist,album,saved,playlist FROM entries WHERE title IS NOT NULL OR artist IS NOT NULL OR album IS NOT NULL
 ),
 chosen AS (SELECT *,row_number() OVER (PARTITION BY uri ORDER BY title IS NOT NULL DESC,artist IS NOT NULL DESC,album IS NOT NULL DESC,saved DESC,playlist DESC,title,artist,album) identity_row FROM variants),
 provenance AS (SELECT uri,max(saved) saved,max(playlist) playlist,sum(rec) rec,count(DISTINCT channel) channels FROM entries GROUP BY uri),
 catalogue AS MATERIALIZED (SELECT p.*,c.title,c.artist,c.album FROM provenance p LEFT JOIN chosen c ON c.uri=p.uri AND c.identity_row=1),
 matched AS MATERIALIZED (
  SELECT DISTINCT uri FROM plays WHERE uri IS NOT NULL
  UNION SELECT DISTINCT uri FROM tech WHERE kind='RawCoreStream' AND metric='event' AND uri IS NOT NULL
 ),
 unresolved AS MATERIALIZED (
  SELECT DISTINCT lower(trim(title)) title, lower(trim(artist)) artist FROM plays
  WHERE uri IS NULL AND media='music' AND trim(coalesce(title,''))<>'' AND trim(coalesce(artist,''))<>''
 ),
 aliases AS MATERIALIZED (SELECT DISTINCT v.uri FROM variants v JOIN unresolved u ON u.title=lower(trim(v.title)) AND u.artist=lower(trim(v.artist))),
 clock AS (SELECT MAX(ts) last FROM history WHERE media='music' AND ms>0 AND (?1 IS NULL OR ts>=?1) AND (?2 IS NULL OR ts<?2)),
 affinity AS MATERIALIZED (
  SELECT lower(trim(h.artist)) artist,count(*) observations FROM history h,clock
  WHERE h.media='music' AND h.ms>0 AND trim(coalesce(h.artist,''))<>'' AND h.ts>clock.last-2592000 AND h.ts<=clock.last
    AND (?1 IS NULL OR h.ts>=?1) GROUP BY lower(trim(h.artist))
 ),
 pool0 AS (
  SELECT c.*, coalesce(affinity.observations,0) recent,
   CASE WHEN matched.uri IS NOT NULL THEN 'recorded'
        WHEN aliases.uri IS NOT NULL THEN 'unverified'
        WHEN c.title IS NULL THEN 'unlabelled' ELSE 'new' END bucket
  FROM catalogue c LEFT JOIN matched ON matched.uri=c.uri LEFT JOIN aliases ON aliases.uri=c.uri
    LEFT JOIN affinity ON affinity.artist=lower(trim(c.artist))
 ),
 pool AS MATERIALIZED (SELECT *,3*saved+2*playlist+MIN(rec,3)+MIN(channels,2)+MIN(recent,3) score FROM pool0),
 available AS (SELECT *,row_number() OVER (PARTITION BY lower(trim(coalesce(artist,''))) ORDER BY score DESC, uri) artist_round
   FROM pool WHERE bucket=?3),
 filtered AS (SELECT * FROM available WHERE ?4='' OR instr(lower(coalesce(title,'')||' '||coalesce(artist,'')||' '||coalesce(album,'')||' '||uri),?4)>0),
 ranked AS (SELECT * FROM filtered ORDER BY artist_round,score DESC,uri LIMIT ?5 OFFSET ?6),
 counts AS (SELECT COUNT(*) all_candidates,COUNT(*) FILTER (WHERE bucket='recorded') recorded,COUNT(*) FILTER (WHERE bucket='new') named,
    COUNT(*) FILTER (WHERE bucket='unverified') uncertain, COUNT(*) FILTER (WHERE bucket='unlabelled') untitled FROM pool)
 SELECT (SELECT COUNT(*) FROM filtered),all_candidates,recorded,named,uncertain,untitled, r.uri,r.title,r.artist,r.album,r.saved,r.playlist,r.rec,r.channels,r.recent,r.score,
   EXISTS(SELECT 1 FROM marks WHERE key=r.uri), r.artist_round
 FROM counts LEFT JOIN ranked r ON 1=1 ORDER BY r.artist_round,r.score DESC,r.uri";
const DISC_COL: &[(&str, &str)] = &[
    ("title", "曲名"),
    ("artist", "アーティスト"),
    ("album", "アルバム"),
    ("source", "ローカルの根拠"),
    ("reason", "選んだ理由"),
    ("score", "ルール点"),
    ("uri", "録音のURI"),
];

/// Return safe track labels from the known music metadata fields only; never display raw events.
fn label(v: Option<String>) -> Option<String> {
    v.map(|s| {
        s.chars()
            .filter(|c| !c.is_control())
            .take(240)
            .collect::<String>()
    })
    .filter(|s| !s.trim().is_empty())
}
fn card(o: Option<String>, p: Option<String>, a: Option<String>, uri: String) -> Value {
    json!({"uri":uri,"title":label(o),"artist":label(p),"album":label(a)})
}
fn summary(label: &str, n: i64) -> Value {
    json!({"label":label,"value":n,"unit":"曲"})
}
fn candidates(c: &Connection, o: &Value, section: &str) -> Answer {
    let (lo, hi) = bounds(o)?;
    let (off, lim) = pagination(o);
    let q = search(o);
    let sql = SQL_PREFIX.replace("{valid}", VALID);
    let mut stmt = c.prepare(&sql).map_err(failure)?;
    let mut cur = stmt
        .query(params![lo, hi, section, q, lim as i64, off as i64])
        .map_err(failure)?;
    let mut rows = Vec::new();
    let mut totals = [0_i64; 6];
    while let Some(r) = cur.next().map_err(failure)? {
        for (i, v) in totals.iter_mut().enumerate() {
            *v = r.get(i).map_err(failure)?
        }
        let Some(uri) = r.get::<_, Option<String>>(6).map_err(failure)? else {
            continue;
        };
        let mut row = card(
            r.get(7).map_err(failure)?,
            r.get(8).map_err(failure)?,
            r.get(9).map_err(failure)?,
            uri,
        );
        let sv: bool = r.get(10).map_err(failure)?;
        let pl: bool = r.get(11).map_err(failure)?;
        let rec: i64 = r.get(12).map_err(failure)?;
        let channels: i64 = r.get(13).map_err(failure)?;
        let recent: i64 = r.get(14).map_err(failure)?;
        let mut src = Vec::new();
        if sv {
            src.push("保存")
        }
        if pl {
            src.push("プレイリスト")
        }
        if rec > 0 {
            src.push("推薦ログ")
        }
        let mut reasons = Vec::new();
        let mut reason_parts = Vec::new();
        if sv {
            reasons.push("保存済み".to_owned());
            reason_parts.push(localized::part("保存済み"))
        }
        if pl {
            reasons.push("リストに収録".to_owned());
            reason_parts.push(localized::part("リストに収録"))
        }
        if rec > 0 {
            let reason = format!("推薦に{rec}枠・{channels}種類で掲載");
            reason_parts.push(localized::dynamic(
                "data.discovery.recommendReason",
                json!({"rec":rec,"channels":channels}),
                &reason,
            ));
            reasons.push(reason)
        }
        if recent > 0 {
            let reason = format!("直近30日の同アーティスト聴取{recent}件");
            reason_parts.push(localized::dynamic(
                "data.discovery.recentReason",
                json!({"recent":recent}),
                &reason,
            ));
            reasons.push(reason)
        }
        if section == "unverified" {
            reasons.push("URIなし履歴に同じ曲名・アーティストがあり、同一録音か不明".to_owned());
            reason_parts.push(localized::part(
                "URIなし履歴に同じ曲名・アーティストがあり、同一録音か不明",
            ))
        }
        if section == "unlabelled" {
            reasons.push("ローカルの曲名なし（URIのみで照合）".to_owned());
            reason_parts.push(localized::part("ローカルの曲名なし（URIのみで照合）"))
        }
        row["source"] = json!(src.join("・"));
        row["reason"] = json!(reasons.join(" / "));
        row["sourceParts"] = json!(src.iter().map(|s| localized::part(s)).collect::<Vec<_>>());
        row["sourceSeparator"] = json!(" · ");
        row["reasonParts"] = json!(reason_parts);
        row["reasonSeparator"] = json!(" / ");
        row["score"] = json!(r.get::<_, i64>(15).map_err(failure)?);
        row["marked"] = json!(r.get::<_, bool>(16).map_err(failure)?);
        rows.push(row);
    }
    let total = totals[0];
    let sum = json!([
        summary("候補の異なる録音", totals[1]),
        summary("履歴でURI一致", totals[2]),
        summary("曲名あり・未記録", totals[3]),
        summary("照合保留", totals[4]),
        summary("曲名なし・未記録", totals[5])
    ]);
    Ok(
        json!({"view":"discovery","section":section,"columns":columns(DISC_COL),"rows":rows,"total":total,"offset":off,"limit":lim,"summary":sum,"note":format!("{NOTE} {RANK_NOTE} 絞り込み期間は傾向の集計だけに適用し、既記録の照合は全期間です。"),
          "noteParts":[localized::part(NOTE),localized::part(RANK_NOTE),localized::part("絞り込み期間は傾向の集計だけに適用し、既記録の照合は全期間です。")],"noteSeparator":" "}),
    )
}

fn rediscovery(c: &Connection, o: &Value) -> Answer {
    let (lo, hi) = bounds(o)?;
    let (off, lim) = pagination(o);
    let q = search(o);
    let sql=r#"WITH clock AS (SELECT MAX(ts) last FROM history WHERE media='music' AND ms>0 AND (?1 IS NULL OR ts>=?1) AND (?2 IS NULL OR ts<?2)),
    train AS MATERIALIZED (SELECT h.* FROM history h,clock WHERE h.media='music' AND h.ms>0 AND h.ts<=clock.last AND {valid}),
    by_uri AS (SELECT uri,count(*) listens,max(ts) last_play FROM train GROUP BY uri),
    meta AS (SELECT uri,NULLIF(trim(title),'') title,NULLIF(trim(artist),'') artist,NULLIF(trim(album),'') album,
      row_number() OVER (PARTITION BY uri ORDER BY NULLIF(trim(title),'') IS NOT NULL DESC, NULLIF(trim(artist),'') IS NOT NULL DESC,ts DESC, title,artist,album) n FROM train),
    heard AS MATERIALIZED (SELECT b.uri,m.title,m.artist,m.album,b.listens,b.last_play FROM by_uri b JOIN meta m ON m.uri=b.uri AND m.n=1),
    old AS (SELECT h.*,(clock.last-h.last_play)/86400 days FROM heard h,clock WHERE h.last_play<=clock.last-7776000),
    ranked AS (SELECT *,row_number() OVER (PARTITION BY lower(trim(coalesce(artist,''))) ORDER BY listens DESC,days DESC,uri) artist_round FROM old),
    filtered AS (SELECT * FROM ranked WHERE ?3='' OR instr(lower(coalesce(title,'')||' '||coalesce(artist,'')||' '||uri),?3)>0),
    batch AS (SELECT * FROM filtered ORDER BY artist_round,listens DESC,days DESC,uri LIMIT ?4 OFFSET ?5)
    SELECT (SELECT count(*) FROM filtered), (SELECT count(*) FROM heard), b.uri,b.title,b.artist,b.album,b.listens,b.days,EXISTS(SELECT 1 FROM marks WHERE key=b.uri)
    FROM (SELECT 1) LEFT JOIN batch b ON 1=1 ORDER BY artist_round,listens DESC,days DESC,uri"#.replace("{valid}",VALID);
    let mut st = c.prepare(&sql).map_err(failure)?;
    let mut cur = st
        .query(params![lo, hi, q, lim as i64, off as i64])
        .map_err(failure)?;
    let mut rows = Vec::new();
    let (mut total, mut known) = (0, 0);
    while let Some(r) = cur.next().map_err(failure)? {
        total = r.get::<_, i64>(0).map_err(failure)?;
        known = r.get::<_, i64>(1).map_err(failure)?;
        let Some(uri) = r.get::<_, Option<String>>(2).map_err(failure)? else {
            continue;
        };
        let mut row = card(
            r.get(3).map_err(failure)?,
            r.get(4).map_err(failure)?,
            r.get(5).map_err(failure)?,
            uri,
        );
        let listens: i64 = r.get(6).map_err(failure)?;
        let days: i64 = r.get(7).map_err(failure)?;
        row["source"] = json!("主履歴（正の再生時間）");
        row["reason"] = json!(format!(
            "主履歴に{listens}件。最後の正の再生記録から{days}日。"
        ));
        row["reasonKey"] = json!("data.discovery.rediscoverReason");
        row["reasonParams"] = json!({"listens":listens,"days":days});
        row["listens"] = json!(listens);
        row["days"] = json!(days);
        row["marked"] = json!(r.get::<_, bool>(8).map_err(failure)?);
        rows.push(row);
    }
    Ok(
        json!({"view":"discovery","section":"rediscovery","columns":columns(&[("title","曲名"),("artist","アーティスト"),("reason","再発掘の根拠"),("listens","正の再生記録"),("days","経過日数"),("uri","録音のURI")]),"rows":rows,"total":total,"offset":off,"limit":lim,
      "summary":[summary("正の再生記録がある録音",known)],"note":"新しい候補ではなく、以前に聴いた曲です。主履歴に正の再生時間があり、直近の正の音楽記録を基準に90日以上空いたURIだけを表示。0 ms・時間不明は再生回数にも最終聴取日にも数えません。回数、経過日数、URIを使いアーティスト別に交互に並べます。"}),
    )
}
fn evaluation(c: &Connection, o: &Value) -> Answer {
    let (off, lim) = pagination(o);
    // All training features are timestamped. Snapshot-only metadata and playlists are NOT features.
    // Hold out the final 30 days by the primary music history's last positive timestamp.
    let (first, last): (Option<i64>, Option<i64>) = c
        .query_row(
            "SELECT min(ts),max(ts) FROM history WHERE media='music' AND ms>0",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(failure)?;
    let mut rows = Vec::new();
    let mut sum = Vec::new();
    let mut status = "データ不足";
    let mut details = "正の聴取履歴が少なくとも60日分必要です。".to_owned();
    if let (Some(first), Some(last)) = (first, last) {
        if last.saturating_sub(first) >= 60 * DAY {
            let split = last - 30 * DAY;
            let sql=r#"WITH early AS MATERIALIZED (
          SELECT uri,COUNT(*) exposures,COUNT(DISTINCT channel) channels,MAX(ts) recent
          FROM recommendations WHERE ts<?1 AND {valid} GROUP BY uri
        ), prior AS MATERIALIZED (
          SELECT DISTINCT uri FROM plays WHERE ts<?1 AND uri IS NOT NULL
          UNION SELECT DISTINCT uri FROM tech WHERE ts<?1 AND kind='RawCoreStream' AND metric='event' AND uri IS NOT NULL
        ), candidates AS MATERIALIZED (
          SELECT e.*,MIN(exposures,3)+MIN(channels,2) score FROM early e LEFT JOIN prior p ON e.uri=p.uri WHERE p.uri IS NULL
        ), outcomes AS MATERIALIZED (SELECT DISTINCT uri FROM history WHERE media='music' AND ms>0 AND ts>=?1 AND ts<=?2 AND uri IS NOT NULL),
        test AS (
          SELECT c.uri, o.uri IS NOT NULL hit,
           row_number() OVER (ORDER BY c.score DESC,c.uri) model_rank,
           row_number() OVER (ORDER BY c.recent DESC,c.uri) baseline_rank
          FROM candidates c LEFT JOIN outcomes o ON o.uri=c.uri
        )
        SELECT count(*),coalesce(sum(hit),0),coalesce(sum(hit) FILTER (WHERE model_rank<=10),0),
          coalesce(sum(hit) FILTER (WHERE baseline_rank<=10),0), (SELECT count(*) FROM outcomes)
        FROM test"#.replace("{valid}",VALID);
            let (n, possible, model, base, outcomes): (i64, i64, i64, i64, i64) = c
                .query_row(&sql, params![split, last], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
                })
                .map_err(failure)?;
            sum.push(summary("訓練時点で照合できる候補", n));
            sum.push(summary("検証期間の正の聴取（URIあり）", outcomes));
            sum.push(summary("検証期間に聴かれた候補", possible));
            if n >= 20 && outcomes >= 5 {
                status = "過去データの参考値";
                for (name, hit) in [
                    ("掲載回数・チャンネル数", model),
                    ("基準：最後の掲載が新しい順", base),
                ] {
                    rows.push(json!({"method":name,"k":10,"hits":hit,"precision":(hit as f64)/10.,"eligible":n,"futureHits":possible}));
                }
                details="二手法が選んだ上位10曲のうち、検証期間にURI一致かつ正の再生記録があった割合です。".into();
            } else {
                details = "訓練候補20曲、検証期間にURI付きで聴いた5曲が最低条件です。".into();
            }
        }
    }
    sum.insert(0, json!({"label":"評価状態","value":status}));
    let total = rows.len();
    Ok(
        json!({"view":"discovery","section":"evaluation","columns":columns(&[("method","方法"),("k","上位候補"),("hits","的中"),("precision","的中割合（0〜1）"),("eligible","候補母数"),("futureHits","検証中に聴かれた候補")]),"total":total,"offset":off,"limit":lim,
       "rows":rows.into_iter().skip(off).take(lim).collect::<Vec<_>>(),"summary":sum,"note":format!("{details} 記録末尾の30日間を検証に分離し、境界前に掲載された推薦ログと当時のURI既記録除外だけを使用。日付のない保存・曲情報・アーティスト嗜好・照合保留は過去時点を再現できないため使いません。本番の全ルールの精度でも、未再生を低評価とみなした結果でもありません。"),
       "noteParts":[localized::part(&details),localized::part("記録末尾の30日間を検証に分離し、境界前に掲載された推薦ログと当時のURI既記録除外だけを使用。日付のない保存・曲情報・アーティスト嗜好・照合保留は過去時点を再現できないため使いません。本番の全ルールの精度でも、未再生を低評価とみなした結果でもありません。")],"noteSeparator":" "}),
    )
}
pub fn query(c: &Connection, o: &Value) -> Answer {
    let section = o["section"].as_str().unwrap_or("new");
    match section {
        "new" | "unlabelled" | "unverified" => candidates(c, o, section),
        "rediscovery" => rediscovery(c, o),
        "evaluation" => evaluation(c, o),
        _ => Err("発掘の表示区分が正しくありません。".into()),
    }
    .map(|mut v| {
        localized::annotate(&mut v, false);
        v
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn db() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE saved(uri TEXT,title TEXT,artist TEXT,album TEXT);CREATE TABLE playlist_items(uri TEXT,title TEXT,artist TEXT,album TEXT);
     CREATE TABLE recommendations(uri TEXT,ts INT,channel TEXT);CREATE TABLE tech(uri TEXT,ts INT,kind TEXT,metric TEXT);CREATE TABLE plays(source TEXT,uri TEXT,ts INT,ms INT,media TEXT,title TEXT,artist TEXT,album TEXT);
     CREATE VIEW history AS SELECT * FROM plays WHERE source=CASE WHEN EXISTS(SELECT 1 FROM plays WHERE source='extended') THEN 'extended' ELSE 'account' END;CREATE TABLE marks(key TEXT PRIMARY KEY);").unwrap();
        c
    }
    fn id(n: i64) -> String {
        format!("spotify:track:{n:022}")
    }
    fn save(c: &Connection, n: i64, t: &str, a: &str) {
        c.execute("INSERT INTO saved VALUES(?,?,?,NULL)", params![id(n), t, a])
            .unwrap();
    }
    fn play(
        c: &Connection,
        n: Option<i64>,
        src: &str,
        t: i64,
        ms: Option<i64>,
        track: &str,
        a: &str,
    ) {
        c.execute(
            "INSERT INTO plays VALUES(?,?,?,?, 'music',?,?,NULL)",
            params![src, n.map(id), t, ms, track, a],
        )
        .unwrap();
    }
    fn rec(c: &Connection, n: i64, date: i64) {
        c.execute(
            "INSERT INTO recommendations VALUES(?,?,'dj')",
            params![id(n), date],
        )
        .unwrap();
    }
    #[test]
    fn all_sources_zero_and_unknown_ms_are_excluded_without_name_merges() {
        let c = db();
        for (n, t, a) in [
            (1, "recorded", "x"),
            (2, "recorded", "x"),
            (3, "legacy", "x"),
            (4, "aux", "a"),
            (5, "unknown duration", "a"),
            (6, "account-only", "x"),
        ] {
            save(&c, n, t, a)
        }
        play(&c, Some(1), "extended", 1, Some(0), "recorded", "x");
        play(&c, None, "account", 1, Some(1), "legacy", "x");
        play(&c, Some(5), "extended", 1, None, "unknown duration", "a");
        play(&c, Some(6), "account", 1, Some(0), "account-only", "x");
        c.execute(
            "INSERT INTO tech VALUES(?,1,'RawCoreStream','event')",
            [id(4)],
        )
        .unwrap();
        rec(&c, 7, 0);
        rec(&c, 7, 0);
        c.execute(
            "INSERT INTO recommendations VALUES('spotify:user:PRIVATE',0,'secret')",
            [],
        )
        .unwrap();
        c.execute("INSERT INTO marks VALUES(?)", [id(2)]).unwrap();
        let a = query(&c, &json!({})).unwrap();
        assert_eq!(a["total"], 1);
        assert_eq!(a["rows"][0]["uri"], id(2));
        assert_eq!(a["rows"][0]["marked"], true);
        let b = query(&c, &json!({"section":"unverified"})).unwrap();
        assert_eq!(b["total"], 1);
        assert_eq!(b["rows"][0]["uri"], id(3));
        let u = query(&c, &json!({"section":"unlabelled"})).unwrap();
        assert_eq!(u["total"], 1);
        assert_eq!(u["rows"][0]["uri"], id(7));
        assert!(u["rows"][0]["title"].is_null());
        assert!(!u.to_string().contains("PRIVATE"));
    }
    #[test]
    fn aliases_are_matched_without_inventing_metadata_or_peeking_ahead() {
        let c = db();
        save(&c, 1, "A title", "Z artist");
        c.execute(
            "INSERT INTO playlist_items VALUES(?,'Z title','A artist','rare')",
            [id(1)],
        )
        .unwrap();
        play(&c, None, "account", 1, Some(1), "A title", "Z artist");
        let u = query(&c, &json!({"section":"unverified"})).unwrap();
        assert_eq!(u["total"], 1);
        let (t, a) = (
            u["rows"][0]["title"].as_str(),
            u["rows"][0]["artist"].as_str(),
        );
        assert!(matches!(
            (t, a),
            (Some("A title"), Some("Z artist")) | (Some("Z title"), Some("A artist"))
        ));
        // As of April 1970, a future positive play must not make an old recording disappear.
        for (n, ts) in [(2, DAY), (3, 100 * DAY), (2, 180 * DAY)] {
            play(&c, Some(n), "extended", ts, Some(1), "song", "artist")
        }
        let old = query(&c, &json!({"section":"rediscovery","to":"1970-04-30"})).unwrap();
        assert_eq!(old["total"], 1);
        assert_eq!(old["rows"][0]["uri"], id(2));
        assert_eq!(old["rows"][0]["listens"], 1);
    }
    #[test]
    fn recent_affinity_scores_and_artist_diversity_resist_duplicates() {
        let c = db();
        save(&c, 1, "A", "same");
        save(&c, 2, "B", "same");
        save(&c, 3, "C", "distinct");
        for n in [1, 2] {
            rec(&c, n, 1);
            rec(&c, n, 1);
        }
        play(&c, Some(90), "extended", 50 * DAY, Some(1), "other", "same");
        play(
            &c,
            Some(91),
            "extended",
            20 * DAY,
            Some(1),
            "boundary",
            "same",
        );
        play(&c, Some(92), "extended", 51 * DAY, Some(0), "zero", "same");
        let v = query(&c, &json!({})).unwrap();
        let a = v["rows"].as_array().unwrap();
        assert_eq!(a[0]["uri"], id(1));
        assert_eq!(a[1]["uri"], id(3));
        assert_eq!(a[2]["uri"], id(2));
        assert_eq!(a[0]["score"], 7);
        assert_eq!(a[2]["score"], 7);
        assert_eq!(a[1]["score"], 3);
        let filtered = query(&c, &json!({"q":"distinct"})).unwrap();
        assert_eq!(filtered["total"], 1);
    }
    #[test]
    fn rediscovery_is_separate_and_uses_positive_duration_only() {
        let c = db();
        play(&c, Some(1), "extended", DAY, Some(1), "return", "a");
        play(&c, Some(1), "extended", 91 * DAY, Some(0), "zero", "a");
        play(&c, Some(2), "extended", 91 * DAY, Some(2), "current", "b");
        play(
            &c,
            Some(3),
            "extended",
            DAY + 1,
            Some(2),
            "one second short",
            "b",
        );
        let r = query(&c, &json!({"section":"rediscovery"})).unwrap();
        assert_eq!(r["total"], 1);
        assert_eq!(r["rows"][0]["days"], 90);
        assert_eq!(r["rows"][0]["listens"], 1);
        assert_eq!(r["rows"][0]["uri"], id(1));
        assert_eq!(query(&c, &json!({})).unwrap()["total"], 0);
    }
    #[test]
    fn past_only_evaluation_never_uses_post_cutoff_impressions_or_current_saved() {
        let c = db();
        let a = query(&c, &json!({"section":"evaluation"})).unwrap();
        assert_eq!(a["total"], 0);
        play(&c, Some(90), "extended", 0, Some(2), "start", "a");
        play(&c, Some(91), "extended", 100 * DAY, Some(2), "end", "b");
        for n in 0..20 {
            rec(&c, n, (30 + n) * DAY)
        }
        for n in 0..4 {
            rec(&c, n, 50 * DAY);
            play(&c, Some(n), "extended", 75 * DAY, Some(3), "listen", "a")
        }
        // A known candidate at train time stays ineligible even with unknown duration.
        rec(&c, 25, DAY);
        play(&c, Some(25), "account", 2 * DAY, None, "prior", "x");
        // At the exact split: not a training impression. Neither it nor a current save can leak.
        for n in 21..24 {
            rec(&c, n, 70 * DAY);
            save(&c, n, "future", "x");
            play(&c, Some(n), "extended", 80 * DAY, Some(1), "future", "x")
        }
        let v = query(&c, &json!({"section":"evaluation"})).unwrap();
        assert_eq!(v["rows"][0]["eligible"], 20);
        assert_eq!(v["rows"][0]["hits"], 4);
        assert_eq!(v["rows"][0]["futureHits"], 4);
        assert_eq!(v["rows"][0]["precision"].as_f64(), Some(0.4));
    }
    #[test]
    fn uri_restrictions_paging_and_empty_after_end() {
        let c = db();
        c.execute_batch("WITH RECURSIVE k(i) AS(SELECT 1 UNION ALL SELECT i+1 FROM k WHERE i<12000) INSERT INTO saved SELECT printf('spotify:track:%022d',i),printf('Track %d',i),'A',NULL FROM k;
     INSERT INTO saved VALUES('spotify:track:123456789012345678901/','invalid: nonbase62','A',NULL);").unwrap();
        let v = query(&c, &json!({"limit":300,"offset":100})).unwrap();
        assert_eq!(v["total"], 12000);
        assert_eq!(v["rows"].as_array().unwrap().len(), 200);
        assert_eq!(v["rows"][0]["uri"], id(101));
        let y = query(&c, &json!({"offset":22000})).unwrap();
        assert_eq!(y["total"], 12000);
        assert!(y["rows"].as_array().unwrap().is_empty());
    }

    #[test]
    fn localization_leaves_recorded_names_and_identity_intact_and_labels_evidence() {
        let c = db();
        save(&c, 1, "未記録", "保存");
        rec(&c, 1, DAY);
        play(&c, Some(2), "extended", DAY, Some(10), "other", "保存");
        let v = query(&c, &json!({})).unwrap();
        let row = &v["rows"][0];
        assert_eq!(row["title"], "未記録");
        assert_eq!(row["artist"], "保存");
        assert!(row.get("titleKey").is_none() && row.get("artistKey").is_none());
        assert_eq!(row["uri"], id(1));
        assert_eq!(row["score"], 6);
        assert_eq!(row["sourceParts"][0]["key"], "data.discovery.saved");
        assert_eq!(
            row["reasonParts"][1]["key"],
            "data.discovery.recommendReason"
        );
        assert_eq!(row["reasonParts"][1]["params"]["rec"], 1);
        assert_eq!(row["reasonParts"][2]["params"]["recent"], 1);
        assert_eq!(v["noteParts"][0]["key"], "data.discovery.unrecordedNote");
        let e = query(&c, &json!({"section":"evaluation"})).unwrap();
        assert_eq!(e["summary"][0]["valueKey"], "data.discovery.insufficient");
        assert_eq!(e["noteParts"][0]["key"], "data.discovery.evalMinDays");
    }
}
