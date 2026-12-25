//! Bounded read models over the importer's canonical history view.
use rusqlite::{
    params_from_iter,
    types::{Value as Sql, ValueRef},
    Connection,
};
use serde_json::{json, Map, Value};

mod detail;
mod i18n;
mod timeline;
mod wrapped;

pub(super) fn augment(c: &Connection, view: &str, o: &Value, result: &mut Value) -> Out<()> {
    detail::augment(c, view, o, result)?;
    i18n::annotate(view, o, result);
    Ok(())
}

const BASE_NOTE: &str =
    "長期履歴があれば長期だけを使用し、通常履歴とは足し合わせません。日付は日本時間です。";
pub(super) type Out<T> = Result<T, String>;
pub(super) type Col<'a> = (&'a str, &'a str, &'a str);
pub(super) fn err(_: rusqlite::Error) -> String {
    "ローカル分析に失敗しました。データの形式を確認してください。".into()
}
pub(super) fn sval(o: &Value, k: &str) -> Out<Option<String>> {
    match o.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s.trim().is_empty() => Ok(None),
        Some(Value::String(s)) if s.chars().count() <= 256 => Ok(Some(s.trim().to_owned())),
        _ => Err(format!(
            "条件 {k} は256文字以内の文字列で指定してください。"
        )),
    }
}
pub(super) fn integer(o: &Value, k: &str) -> Out<Option<i64>> {
    match o.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_i64()
            .map(Some)
            .ok_or_else(|| format!("条件 {k} は整数で指定してください。")),
    }
}
pub(super) fn choice<'a>(o: &Value, k: &str, allowed: &'a [&'a str], default: &'a str) -> Out<&'a str> {
    match sval(o, k)? {
        None => Ok(default),
        Some(v) => allowed
            .iter()
            .copied()
            .find(|s| *s == v)
            .ok_or_else(|| format!("条件 {k} の指定が不正です。")),
    }
}
// Days since 1970-01-01 in the proleptic Gregorian calendar.
pub(super) fn midnight_jst(date: &str) -> Out<i64> {
    let b = date.as_bytes();
    let bad = || "日付は実在する YYYY-MM-DD で指定してください。".to_owned();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || b.iter()
            .enumerate()
            .any(|(i, x)| i != 4 && i != 7 && !x.is_ascii_digit())
    {
        return Err(bad());
    }
    let y = date[..4].parse::<i64>().map_err(|_| bad())?;
    let m = date[5..7].parse::<i64>().map_err(|_| bad())?;
    let d = date[8..].parse::<i64>().map_err(|_| bad())?;
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    if y == 0
        || !(1..=12).contains(&m)
        || !(1..=[
            31,
            if leap { 29 } else { 28 },
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ][(m - 1) as usize])
            .contains(&d)
    {
        return Err(bad());
    }
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    Ok((era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468) * 86400 - 32400)
}
/// Fixed JST wall-clock inputs from a local day drill. Never parse host time zones.
/// Both endpoints are needed and a query uses the half-open interval [start,end).
fn timestamp_jst(s: &str) -> Out<i64> {
    let invalid = || "data.error.jstTimeRange".to_owned();
    let b = s.as_bytes();
    if b.len() != 19
        || b[4] != b'-' || b[7] != b'-' || b[10] != b' '
        || b[13] != b':' || b[16] != b':'
        || b.iter().enumerate().any(|(i, v)| ![4,7,10,13,16].contains(&i) && !v.is_ascii_digit())
    {
        return Err(invalid());
    }
    let day = midnight_jst(&s[..10]).map_err(|_| invalid())?;
    let hour = s[11..13].parse::<i64>().map_err(|_| invalid())?;
    let minute = s[14..16].parse::<i64>().map_err(|_| invalid())?;
    let second = s[17..19].parse::<i64>().map_err(|_| invalid())?;
    if hour > 23 || minute > 59 || second > 59 {
        return Err(invalid());
    }
    day.checked_add(hour * 3600 + minute * 60 + second).ok_or_else(invalid)
}
fn explicit_time_bounds(o: &Value) -> Out<Option<(i64, i64)>> {
    let start = o.get("fromAt").filter(|v| !v.is_null());
    let end = o.get("toAtExclusive").filter(|v| !v.is_null());
    match (start, end) {
        (None, None) => Ok(None),
        (Some(Value::String(a)), Some(Value::String(b))) => {
            let a = timestamp_jst(a)?;
            let b = timestamp_jst(b)?;
            if a >= b { return Err("data.error.jstTimeRange".into()); }
            Ok(Some((a,b)))
        }
        _ => Err("data.error.jstTimeRange".into()),
    }
}
#[derive(Default)]
pub(super) struct Filters {
    pub(super) terms: Vec<String>,
    pub(super) args: Vec<Sql>,
}
impl Filters {
    pub(super) fn arg(&mut self, x: impl Into<Sql>) -> String {
        self.args.push(x.into());
        format!("?{}", self.args.len())
    }
    pub(super) fn sql(&self) -> String {
        if self.terms.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", self.terms.join(" AND "))
        }
    }
    pub(super) fn search(&mut self, o: &Value, fields: &[&str]) -> Out<()> {
        if let Some(q) = sval(o, "q")? {
            let p = self.arg(q);
            self.terms.push(format!(
                "({})",
                fields
                    .iter()
                    .map(|f| format!("instr(lower(coalesce({f},'')),lower({p}))>0"))
                    .collect::<Vec<_>>()
                    .join(" OR ")
            ));
        }
        Ok(())
    }
    pub(super) fn history(o: &Value, search: bool) -> Out<Self> {
        let mut f = Self::default();
        let from = sval(o, "from")?.map(|s| midnight_jst(&s)).transpose()?;
        let to = sval(o, "to")?.map(|s| midnight_jst(&s)).transpose()?;
        if matches!((from,to),(Some(a),Some(b)) if a>b) {
            return Err("開始日は終了日以前にしてください。".into());
        }
        for (bound, op) in [(from, ">="), (to.map(|x| x + 86400), "<")] {
            if let Some(ts) = bound {
                let p = f.arg(ts);
                f.terms.push(format!("ts{op}{p}"));
            }
        }
        if let Some((a, b)) = explicit_time_bounds(o)? {
            let lo = f.arg(a);
            let hi = f.arg(b);
            f.terms.push(format!("ts>={lo}"));
            f.terms.push(format!("ts<{hi}"));
        }
        let media = choice(
            o,
            "media",
            &["all", "music", "podcast", "audiobook", "video", "unknown"],
            "all",
        )?;
        if media != "all" {
            let p = f.arg(media.to_string());
            f.terms.push(format!("media={p}"));
        }
        if let Some(uri) = sval(o, "uri")? {
            let p = f.arg(uri);
            f.terms.push(format!("uri={p}"));
        }
        if search {
            f.search(o, &["title", "artist", "album", "uri"])?;
        }
        Ok(f)
    }
}
pub(super) fn records(c: &Connection, sql: &str, args: &[Sql]) -> Out<Vec<Value>> {
    let mut s = c.prepare(sql).map_err(err)?;
    let names = s
        .column_names()
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let rows = s
        .query_map(params_from_iter(args), |row| {
            let mut m = Map::new();
            for (i, k) in names.iter().enumerate() {
                let x = match row.get_ref(i)? {
                    ValueRef::Null => Value::Null,
                    ValueRef::Integer(n) => json!(n),
                    ValueRef::Real(n) => json!(n),
                    ValueRef::Text(t) => Value::String(String::from_utf8_lossy(t).into_owned()),
                    ValueRef::Blob(_) => Value::Null,
                };
                m.insert(k.clone(), x);
            }
            Ok(Value::Object(m))
        })
        .map_err(err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(err)?;
    Ok(rows)
}
// Use a single real history row for a URI-group's displayed metadata,
// not independent MIN values which could fabricate an artist/album pairing.
fn representative(c: &Connection, row: &mut Value) -> Out<()> {
    if let Some(id) = row["representativeId"].as_i64() {
        if let Some(actual) = records(
            c,
            "SELECT title,artist,album FROM history WHERE id=?1 LIMIT 1",
            &[id.into()],
        )?
        .into_iter()
        .next()
        {
            for k in ["title", "artist", "album"] {
                row[k] = actual[k].clone();
            }
        }
    }
    if let Some(m) = row.as_object_mut() {
        m.remove("representativeId");
    }
    Ok(())
}
pub(super) fn cell(c: &Connection, sql: &str, args: &[Sql]) -> Out<i64> {
    c.query_row(sql, params_from_iter(args), |r| r.get(0))
        .map_err(err)
}
pub(super) fn cols(list: &[Col<'_>]) -> Vec<Value> {
    list.iter()
        .map(|(k, l, f)| json!({"key":k,"label":l,"format":f}))
        .collect()
}
pub(super) fn stat(label: &str, value: Value, unit: &str) -> Value {
    json!({"label":label,"value":value,"unit":unit})
}
pub(super) struct Page {
    pub(super) offset: i64,
    pub(super) limit: i64,
}
impl Page {
    pub(super) fn new(o: &Value) -> Out<Self> {
        let offset = integer(o, "offset")?.unwrap_or(0);
        if offset < 0 {
            return Err("ページ位置が不正です。".into());
        }
        let limit = integer(o, "limit")?.unwrap_or(40).clamp(1, 200);
        Ok(Self { offset, limit })
    }
    pub(super) fn suffix(&self) -> String {
        format!(" LIMIT {} OFFSET {}", self.limit, self.offset)
    }
    pub(super) fn result(
        &self,
        view: &str,
        columns: &[Col<'_>],
        rows: Vec<Value>,
        total: i64,
        summary: Vec<Value>,
        note: &str,
    ) -> Value {
        json!({"view":view,"columns":cols(columns),"rows":rows,"total":total,"offset":self.offset,"limit":self.limit,"summary":summary,"note":note})
    }
}
pub(super) fn query(c: &Connection, view: &str, o: &Value) -> Out<Value> {
    if view == "timeline" {
        return timeline::query(c, o);
    }
    if matches!(
        view,
        "play_detail" | "track_detail" | "artist_detail" | "album_detail"
    ) {
        return detail::query(c, view, o);
    }
    let p = Page::new(o)?;
    match view {
        "overview" => overview(c, o, &p),
        "history" => history(c, o, &p),
        "rankings" => rankings(c, o, &p),
        "library" => library(c, o, &p),
        "playlists" => playlists(c, o, &p),
        "wrapped" => wrapped(c, o, &p),
        "year_review" => wrapped::query(c, o, &p),
        _ => Err("未対応の画面です。".into()),
    }
}
fn overview(c: &Connection, o: &Value, p: &Page) -> Out<Value> {
    let f = Filters::history(o, true)?;
    let from = format!(" FROM history{}", f.sql());
    let totals=records(c,&format!("SELECT count(*) n,count(CASE WHEN ms>0 THEN 1 END) audible,sum(CASE WHEN ms>=0 THEN ms END) duration,count(CASE WHEN ms=0 THEN 1 END) zero,count(CASE WHEN ms IS NULL OR ms<0 THEN 1 END) missing,count(DISTINCT CASE WHEN ms>0 THEN date(ts,'unixepoch','+9 hours') END) days,min(ts) earliest,max(ts) latest{from}"),&f.args)?;
    let t = &totals[0];
    let months=format!("SELECT strftime('%Y-%m',ts,'unixepoch','+9 hours') month,count(*) events,count(CASE WHEN ms>0 THEN 1 END) plays,sum(CASE WHEN ms>=0 THEN ms END) ms,count(CASE WHEN ms=0 THEN 1 END) zero,count(CASE WHEN ms IS NULL OR ms<0 THEN 1 END) missing{from} GROUP BY month");
    let total = cell(c, &format!("SELECT count(*) FROM ({months})"), &f.args)?;
    let rows = records(
        c,
        &format!("{months} ORDER BY month DESC{}", p.suffix()),
        &f.args,
    )?;
    let source: Option<String> = c
        .query_row("SELECT (SELECT source FROM history LIMIT 1)", [], |r| {
            r.get(0)
        })
        .map_err(err)?;
    let source_label = match source.as_deref() {
        Some("extended") => "長期履歴",
        Some("account") => "通常履歴",
        _ => "履歴なし",
    };
    let summary = vec![
        stat("再生時間", t["duration"].clone(), "ms"),
        stat("再生（0ms超）", t["audible"].clone(), "回"),
        stat("再生した日", t["days"].clone(), "日"),
        stat("履歴記録", t["n"].clone(), "件"),
        stat("0msの記録", t["zero"].clone(), "件"),
        stat("時間不明", t["missing"].clone(), "件"),
        stat("集計元", json!(source_label), ""),
    ];
    Ok(p.result("overview",&[("month","月（JST）","text"),("plays","再生","number"),("ms","再生時間","duration"),("events","履歴記録","number"),("zero","0ms","number"),("missing","時間不明","number")],rows,total,summary,&format!("{BASE_NOTE} 再生は時間が0msを超える記録。時間不明は合計に加えず、全件不明なら合計も不明です。")))
}
fn history(c: &Connection, o: &Value, p: &Page) -> Out<Value> {
    let f = Filters::history(o, true)?;
    let order = match choice(o, "sort", &["newest", "oldest", "longest"], "newest")? {
        "oldest" => "ts ASC,id ASC",
        "longest" => "(ms IS NULL OR ms<0) ASC,ms DESC,ts DESC,id DESC",
        _ => "ts DESC,id DESC",
    };
    let from = format!(" FROM history{}", f.sql());
    let total = cell(c, &format!("SELECT count(*){from}"), &f.args)?;
    let rows=records(c,&format!("SELECT id,ts,datetime(ts,'unixepoch','+9 hours') AS at,title,artist,album,media,uri,CASE WHEN ms>=0 THEN ms END ms,skipped,shuffle,offline,platform,reason_start,reason_end,source{from} ORDER BY {order}{}",p.suffix()),&f.args)?;
    Ok(p.result(
        "history",
        &[
            ("at", "再生日時（JST）", "text"),
            ("title", "タイトル", "text"),
            ("artist", "アーティスト・番組", "text"),
            ("album", "アルバム", "text"),
            ("ms", "記録時間", "duration"),
            ("media", "種類", "media"),
            ("skipped", "スキップ", "boolean"),
        ],
        rows,
        total,
        vec![stat("一致する記録", json!(total), "件")],
        &format!("{BASE_NOTE} 0msや時間不明の記録も履歴に表示します。"),
    ))
}
fn rankings(c: &Connection, o: &Value, p: &Page) -> Out<Value> {
    let mut f = Filters::history(o, false)?;
    let group = choice(o, "group", &["track", "artist", "album"], "track")?;
    let metric = choice(o, "metric", &["plays", "time", "revisits", "plays30"], "plays")?;
    f.terms.push("ms>0".into());
    let (key,fields,valid,label)=match group{
        "artist"=>("printf('artist|%Q|%Q',media,artist)","min(artist) title,min(artist) artist,NULL album,NULL uri","nullif(artist,'') IS NOT NULL","アーティスト・番組"),
        "album"=>("printf('album|%Q|%Q|%Q',media,artist,album)","min(album) title,min(artist) artist,min(album) album,NULL uri","nullif(album,'') IS NOT NULL","アルバム"),
        _=>("CASE WHEN nullif(uri,'') IS NOT NULL THEN 'uri|'||uri ELSE printf('fields|%Q|%Q|%Q|%Q',media,title,artist,album) END","min(nullif(title,'')) title,min(nullif(artist,'')) artist,min(nullif(album,'')) album,min(nullif(uri,'')) uri","(nullif(uri,'') IS NOT NULL OR nullif(title,'') IS NOT NULL)","作品"),
    };
    f.terms.push(valid.into());
    let having = if let Some(search) = sval(o, "q")? {
        let x = f.arg(search);
        // A URI whose label changed remains one item. Searching its old name must not shorten its totals.
        let hit = ["title", "artist", "album", "uri"]
            .iter()
            .map(|k| format!("instr(lower(coalesce(history.{k},'')),lower({x}))>0"))
            .collect::<Vec<_>>()
            .join(" OR ");
        format!(" HAVING max(CASE WHEN {hit} THEN 1 ELSE 0 END)=1")
    } else {
        String::new()
    };
    let having = if metric == "plays30" {
        format!("{having}{} count(CASE WHEN ms>=30000 THEN 1 END)>0", if having.is_empty() { " HAVING" } else { " AND" })
    } else { having };
    let body=format!("SELECT {key} entity,{fields},CASE WHEN min(media)=max(media) THEN min(media) END artworkMedia,max(id) representativeId,count(DISTINCT printf('%Q|%Q|%Q',title,artist,album)) metadataVariants,count(*) plays,count(CASE WHEN ms>=30000 THEN 1 END) plays30,sum(ms) ms,count(DISTINCT date(ts,'unixepoch','+9 hours')) days,max(count(DISTINCT date(ts,'unixepoch','+9 hours'))-1,0) revisits FROM history{} GROUP BY entity{having}",f.sql());
    let total = cell(
        c,
        &format!(
            "SELECT count(*) FROM (SELECT {key} k FROM history{} GROUP BY k{having})",
            f.sql()
        ),
        &f.args,
    )?;
    let order = match metric {
        "time" => "ms DESC,plays DESC",
        "plays30" => "plays30 DESC,plays DESC,ms DESC",
        "revisits" => "revisits DESC,plays DESC,ms DESC",
        _ => "plays DESC,ms DESC",
    };
    let mut rows = records(
        c,
        &format!(
            "{body} ORDER BY {order},title COLLATE NOCASE,entity{}",
            p.suffix()
        ),
        &f.args,
    )?;
    for (i, row) in rows.iter_mut().enumerate() {
        if group == "track" {
            representative(c, row)?;
        } else if let Some(m) = row.as_object_mut() {
            m.remove("representativeId");
            m.remove("metadataVariants");
        }
        row["rank"] = json!(p.offset + i as i64 + 1);
    }
    Ok(p.result("rankings",&[("rank","順位","number"),("title",label,"text"),("artist","名義","text"),("plays","再生","number"),("plays30","30秒以上","number"),("ms","再生時間","duration"),("days","再生日数","number"),("revisits","再訪日数","number")],rows,total,vec![stat("ランキング対象",json!(total),"組")],&format!("{BASE_NOTE} 時間が0msを超える記録が対象。再訪は期間内の異なる再生日数から初日を除いた数です。作品はURI優先。同一URIの表記が複数あれば、代表には実際の同一行の名称を使います。URIなしは種類・作品名・名義・アルバムの一致で集計します。名義は同名を区別できず、アルバムは名義と組み合わせます。検索しても該当項目の期間内合計は変わりません。")))
}
fn library(c: &Connection, o: &Value, p: &Page) -> Out<Value> {
    let mut f = Filters::default();
    f.search(o, &["title", "artist", "album", "uri"])?;
    if let Some(kind) = sval(o, "kind")? {
        if kind != "all" {
            let x = f.arg(kind);
            f.terms.push(format!("kind={x}"));
        }
    }
    let from = format!(" FROM saved{}", f.sql());
    let total = cell(c, &format!("SELECT count(*){from}"), &f.args)?;
    let rows=records(c,&format!("SELECT kind,title,artist,album,uri{from} ORDER BY title IS NULL,title COLLATE NOCASE,artist COLLATE NOCASE,album COLLATE NOCASE,kind,uri,rowid{}",p.suffix()),&f.args)?;
    Ok(p.result(
        "library",
        &[
            ("title", "タイトル", "text"),
            ("artist", "名義", "text"),
            ("album", "アルバム", "text"),
            ("kind", "保存の種類", "kind"),
        ],
        rows,
        total,
        vec![stat("保存項目", json!(total), "件")],
        "取り込んだ保存項目の一覧です。保存されたことを再生回数には数えません。",
    ))
}
/// The export's ordinal, not a display string, is the local list identity.
/// Legacy snapshots have only item rows; the union also shows newly imported empty lists.
fn playlist_catalog(c: &Connection) -> Out<(String,bool)> {
    let table_exists = cell(
        c,
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='playlist_lists')",
        &[],
    )? != 0;
    let metadata = if table_exists {
        "SELECT list_id,name,uri FROM playlist_lists"
    } else {
        "SELECT NULL list_id,NULL name,NULL uri WHERE 0"
    };
    // Same Unicode White_Space set as Rust str::trim. Keep the original string
    // (including its leading and trailing spaces), testing only whether it is blank.
    let blank = "trim(m.name,char(9,10,11,12,13,32,133,160,5760,8192,8193,8194,8195,8196,8197,8198,8199,8200,8201,8202,8232,8233,8239,8287,12288))";
    Ok((format!(
        "WITH metadata AS ({metadata}),
        list_ids AS (SELECT list_id FROM metadata UNION SELECT list_id FROM playlist_items),
        list_info AS (
          SELECT l.list_id listId,m.name,m.uri,
            CASE WHEN m.list_id IS NULL THEN 'legacy'
              WHEN m.name IS NULL OR {blank}='' THEN 'missing' ELSE 'known' END nameStatus
          FROM list_ids l LEFT JOIN metadata m ON m.list_id=l.list_id
        ),
        catalog AS (
          SELECT *,CASE WHEN nameStatus='known' THEN name ELSE 'プレイリスト '||listId END title
          FROM list_info
        )"
    ),table_exists))
}
fn playlist_display(r: &mut Value) {
    // Only an explicitly exported canonical playlist URI may drive an external link.
    if !r["uri"].as_str().is_some_and(|s| {
        s.strip_prefix("spotify:playlist:").is_some_and(|id|
            id.len()==22 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
    }) {
        r["uri"] = Value::Null;
    }
    r["nameStatusLabel"] = json!(match r["nameStatus"].as_str() {
        Some("known") => "名称あり",
        Some("missing") => "名称未提供",
        _ => "旧取込・名称未保存",
    });
}
fn playlists(c: &Connection, o: &Value, p: &Page) -> Out<Value> {
    let (catalog,table_exists) = playlist_catalog(c)?;
    // Metadata recovery is a profile-wide state, independent of search/pagination.
    let totals = records(c,&format!("{catalog} SELECT count(*) lists,
        count(CASE WHEN nameStatus='legacy' THEN 1 END) legacy,
        count(CASE WHEN nameStatus='missing' THEN 1 END) missing FROM catalog"),&[])?;
    let counts = &totals[0];
    let total_lists = counts["lists"].as_i64().unwrap_or(0);
    let legacy_lists = counts["legacy"].as_i64().unwrap_or(0);
    let missing_lists = counts["missing"].as_i64().unwrap_or(0);
    let metadata_status = if total_lists==0 { "none" } else if !table_exists { "legacy" }
        else if legacy_lists>0 { "missing" } else { "complete" };
    let mut f = Filters::default();
    let mut result = if let Some(id) = integer(o, "listId")? {
        if id < 1 {
            return Err("プレイリスト番号が不正です。".into());
        }
        // The detail title and counts describe the full selected list, not the filtered items.
        let mut selected = records(c,&format!("{catalog}
            SELECT listId,name,title,uri,nameStatus,
            (SELECT count(*) FROM playlist_items WHERE list_id=?1) items,
            (SELECT count(added_date) FROM playlist_items WHERE list_id=?1) dated
            FROM catalog WHERE listId=?1"),&[id.into()])?.into_iter().next();
        if let Some(row) = selected.as_mut() { playlist_display(row); }
        let x = f.arg(id);
        f.terms.push(format!("list_id={x}"));
        f.search(o, &["title", "artist", "album", "uri"])?;
        let from = format!(" FROM playlist_items{}", f.sql());
        let total = cell(c, &format!("SELECT count(*){from}"), &f.args)?;
        let rows=records(c,&format!("SELECT list_id listId,title,artist,album,uri,added_date addedDate{from} ORDER BY rowid{}",p.suffix()),&f.args)?;
        let mut result = p.result(
            "playlists",
            &[
                ("title", "タイトル", "text"),
                ("artist", "名義", "text"),
                ("album", "アルバム", "text"),
                ("addedDate", "追加日", "text"),
            ],
            rows,
            total,
            vec![
                stat("リスト番号", json!(id), ""),
                stat("一致する項目", json!(total), "件"),
            ],
            "取り込んだ項目順に表示します。追加日がない項目も含みます。",
        );
        result["playlist"] = json!(selected);
        result
    } else {
        // Filter list identities, not their items: each list's counts remain unchanged.
        if let Some(q) = sval(o, "q")? {
            let x = f.arg(q);
            f.terms.push(format!("(
              instr(lower(coalesce(name,'')),lower({x}))>0 OR CAST(listId AS TEXT)={x}
              OR (nameStatus<>'known' AND (
                instr('プレイリスト '||listId,{x})>0 OR
                instr(lower('Playlist '||listId),lower({x}))>0 OR
                instr('播放列表 '||listId,{x})>0 OR
                instr('播放清單 '||listId,{x})>0 OR
                instr('재생목록 '||listId,{x})>0))
              OR listId IN (SELECT list_id FROM playlist_items WHERE
                instr(lower(coalesce(title,'')),lower({x}))>0 OR
                instr(lower(coalesce(artist,'')),lower({x}))>0 OR
                instr(lower(coalesce(album,'')),lower({x}))>0 OR
                instr(lower(coalesce(uri,'')),lower({x}))>0)
            )"));
        }
        let sort = choice(o,"sort",&["id","name","items"],"id")?;
        let order = match sort {
            "name" => "(nameStatus<>'known'),CASE WHEN nameStatus='known' THEN name END COLLATE NOCASE,listId",
            "items" => "items DESC,listId",
            _ => "listId",
        };
        let total = cell(c,&format!("{catalog} SELECT count(*) FROM catalog{}",f.sql()),&f.args)?;
        let rows_sql = format!("{catalog},
            item_counts AS (SELECT list_id,count(*) items,count(added_date) dated FROM playlist_items GROUP BY list_id)
            SELECT listId,name,title,uri,nameStatus,coalesce(item_counts.items,0) items,
              coalesce(item_counts.dated,0) dated
            FROM catalog LEFT JOIN item_counts ON listId=item_counts.list_id{}
            ORDER BY {order}{}", f.sql(),p.suffix());
        let mut rows=records(c,&rows_sql,&f.args)?;
        for row in &mut rows { playlist_display(row); }
        p.result("playlists",
            &[("title","プレイリスト","text"),("items","項目数","number"),("dated","追加日のある項目","number")],
            rows,total,vec![stat("プレイリスト",json!(total),"件")],
            "リストを選ぶと内訳が開きます。取込資料の名称をそのまま表示します。名称が未提供の場合や旧取込で名称が保存されていない場合だけ番号を表示します。空のリストも含みます。")
    };
    result["metadataStatus"] = json!(metadata_status);
    result["restoreAvailable"] = json!(legacy_lists>0);
    result["missingNameCount"] = json!(legacy_lists+missing_lists);
    Ok(result)
}
const WRAPPED_METRICS: &[(&str, &str, &str)] = &[
    ("total_ms", "総再生時間", "ms"),
    ("unique_tracks", "聴いた曲の数", "曲"),
    ("unique_artists", "聴いたアーティスト数", "組"),
    ("total_genres", "ジャンル数", "種"),
    ("completed_albums", "聴き通したアルバム数", "枚"),
    ("top_artist_ms", "トップアーティスト再生時間", "ms"),
    ("listening_days", "再生した日数", "日"),
    ("streak_days", "連続再生日数", "日"),
    ("top_track", "トップソング", "回"),
    ("top_track_ms", "トップソング再生時間", "ms"),
    ("top_artist", "トップアーティスト", ""),
    ("top_album", "トップアルバム", ""),
    ("top_genre", "トップジャンル", ""),
];
fn wrapped_metric(code: &str) -> (&'static str, &'static str) {
    WRAPPED_METRICS
        .iter()
        .find_map(|&(k, label, unit)| (k == code).then_some((label, unit)))
        .unwrap_or(("その他の公式指標", ""))
}
fn pretty_value(v: &Value, unit: &str) -> Value {
    if v.is_null() {
        return Value::Null;
    }
    let n = v.as_i64().or_else(|| {
        v.as_f64().and_then(|x| {
            if x.is_finite() && x.fract() == 0.0 && x >= 0.0 && x < (i64::MAX as f64) {
                Some(x as i64)
            } else {
                None
            }
        })
    });
    if unit == "ms" {
        if let Some(ms) = n.filter(|n| *n >= 0) {
            let s = ms / 1000;
            return json!(if ms == 0 {
                "0秒".to_owned()
            } else if ms < 1000 {
                format!("{ms}ミリ秒")
            } else if s >= 3600 {
                format!("{}時間{}分{}秒", s / 3600, s / 60 % 60, s % 60)
            } else if s >= 60 {
                format!("{}分{}秒", s / 60, s % 60)
            } else {
                format!("{s}秒")
            });
        }
    }
    let raw = match v {
        Value::Number(num) => n.map(|x| x.to_string()).unwrap_or_else(|| num.to_string()),
        Value::String(s) => s.clone(),
        _ => return Value::Null,
    };
    json!(format!("{raw}{unit}"))
}
fn wrapped(c: &Connection, o: &Value, p: &Page) -> Out<Value> {
    let mut f = Filters::default();
    if let Some(year) = integer(o, "year")? {
        if !(1..=9999).contains(&year) {
            return Err("年度の指定が不正です。".into());
        }
        let x = f.arg(year);
        f.terms.push(format!("w.year={x}"));
    }
    // At most one alias per URI: mixed labels are never silently disambiguated. URI-less names never join.
    let q = sval(o, "q")?;
    let like = if let Some(s) = q {
        let localized = WRAPPED_METRICS
            .iter()
            .filter_map(|&(k, label, _)| i18n::metric_label_matches(label, &s).then(|| f.arg(k.to_owned())))
            .collect::<Vec<_>>();
        let mut extra = if localized.is_empty() {
            String::new()
        } else {
            format!(" OR metric IN ({})", localized.join(","))
        };
        if i18n::metric_label_matches("その他の公式指標", &s) {
            let known = WRAPPED_METRICS.iter().map(|(k, _, _)| f.arg((*k).to_owned())).collect::<Vec<_>>();
            extra.push_str(&format!(" OR metric NOT IN ({})", known.join(",")));
        }
        let x = f.arg(s);
        format!(" WHERE instr(lower(coalesce(name,'')),lower({x}))>0 OR instr(lower(metric),lower({x}))>0 OR instr(lower(coalesce(uri,'')),lower({x}))>0 OR instr(cast(year AS TEXT),{x})>0{extra}")
    } else {
        String::new()
    };
    let filter = f.sql();
    let core=format!("WITH raw AS (SELECT w.rowid rid,w.year,w.metric,w.rank,w.uri,nullif(w.label,'') label,w.value FROM wrapped w{filter}),
        wanted AS (SELECT DISTINCT uri FROM raw WHERE uri IS NOT NULL AND label IS NULL),
        candidates AS (
            SELECT h.uri,h.title nm FROM history h JOIN wanted t ON t.uri=h.uri WHERE nullif(h.title,'') IS NOT NULL
            UNION ALL SELECT s.uri,coalesce(nullif(s.title,''),CASE s.kind WHEN 'artist' THEN nullif(s.artist,'') WHEN 'album' THEN nullif(s.album,'') END) FROM saved s JOIN wanted t ON t.uri=s.uri
            UNION ALL SELECT i.uri,i.title FROM playlist_items i JOIN wanted t ON t.uri=i.uri WHERE nullif(i.title,'') IS NOT NULL),
        names AS (SELECT uri,min(nm) name,count(DISTINCT nm) variants FROM candidates GROUP BY uri),
        named AS (SELECT r.*,CASE WHEN label IS NOT NULL THEN label WHEN n.variants=1 THEN n.name END name,
            CASE WHEN label IS NOT NULL THEN 'official' WHEN n.variants=1 THEN 'local' WHEN n.variants>1 THEN 'ambiguous' ELSE 'absent' END nameSource
            FROM raw r LEFT JOIN names n ON n.uri=r.uri)
        ");
    let pagebase = format!(" FROM named{like}");
    let total = if like.is_empty() {
        cell(
            c,
            &format!("SELECT count(*) FROM wrapped w{filter}"),
            &f.args,
        )?
    } else {
        cell(c, &format!("{core} SELECT count(*){pagebase}"), &f.args)?
    };
    let mut rows=records(c,&format!("{core} SELECT year,metric,rank,uri,name,value,nameSource{pagebase} ORDER BY year DESC,metric,(rank IS NULL),rank,rid{}",p.suffix()),&f.args)?;
    for row in &mut rows {
        let (name, unit) = wrapped_metric(row["metric"].as_str().unwrap_or(""));
        // Older profiles stored a concept URI in the label column. It
        // identifies an official item, but is never a provided genre name.
        let concept = if row["metric"] == "top_genre" {
            [row["uri"].as_str(), row["name"].as_str()]
                .into_iter()
                .flatten()
                .find(|x| {
                    x.strip_prefix("spotify:concept:").is_some_and(|id| {
                        id.len() == 22 && id.bytes().all(|b| b.is_ascii_alphanumeric())
                    })
                })
                .map(str::to_owned)
        } else {
            None
        };
        if let Some(id) = concept {
            row["identifier"] = json!(id);
            row["uri"] = json!(id);
            row["name"] = Value::Null;
            row["nameSource"] = json!("identifier");
        }
        let source = row["nameSource"].as_str().unwrap_or("");
        row["evidence"] = json!(match source {
            "identifier" => "公式Wrappedに概念IDのみ（名称未提供）",
            "official" => "公式Wrappedに名称あり",
            "local" => "公式WrappedのURIと取込データの名称が一致",
            "ambiguous" => "公式Wrapped（同一URIに複数名称、名前は不明）",
            _ =>
                if row["rank"].is_null() {
                    "公式Wrappedの集計値"
                } else {
                    "公式Wrapped（名称の提供・照合なし）"
                },
        });
        row["metricLabel"] = json!(name);
        row["unit"] = json!(unit);
        row["valueText"] = pretty_value(&row["value"], unit);
    }
    let years = records(
        c,
        "SELECT DISTINCT year FROM wrapped WHERE year IS NOT NULL ORDER BY year DESC LIMIT 200",
        &[],
    )?;
    let mut result=p.result("wrapped",&[("year","年度","number"),("metricLabel","公式指標","text"),("rank","順位","number"),("name","名称","text"),("valueText","公式値","text"),("evidence","根拠","text")],rows,total,vec![stat("一致する公式項目",json!(total),"件")],"Spotifyが提供した年度別のWrappedだけを表示します。公式順位と履歴から計算したランキングは別物です。名称は公式ラベルまたは同一URIの一意なローカル名称に限り、未提供値・不明な名称を推測しません。");
    result["years"] = Value::Array(years.iter().map(|v| v["year"].clone()).collect());
    Ok(result)
}
#[cfg(test)]
mod tests;
