//! Offline, evidence-bounded telemetry. An event is never joined to another by timestamp.
use chrono::{Datelike, Days, NaiveDate};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::collections::BTreeMap;
mod distributions;
pub(super) mod localized;
use distributions::Distributions;

pub(super) type Answer = Result<Value, String>;
pub(super) fn failure(_: rusqlite::Error) -> String {
    "取り込み済みデータを集計できませんでした。".into()
}
pub(super) fn bounds(o: &Value) -> Result<(Option<i64>, Option<i64>), String> {
    fn day(v: Option<&Value>) -> Result<Option<NaiveDate>, String> {
        let s = match v {
            None | Some(Value::Null) => return Ok(None),
            Some(Value::String(s)) if s.is_empty() => return Ok(None),
            Some(Value::String(s)) => s,
            _ => return Err("日付は YYYY-MM-DD で指定してください。".into()),
        };
        if s.len() != 10 || !s.is_ascii() {
            return Err("日付が正しくありません。".into());
        }
        NaiveDate::parse_from_str(s, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| "日付が正しくありません。".into())
    }
    let lo = day(o.get("from"))?;
    let hi = day(o.get("to"))?;
    if matches!((lo,hi),(Some(a),Some(b)) if a>b) {
        return Err("終了日は開始日以降にしてください。".into());
    }
    let seconds = |d: NaiveDate| d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp() - 32400;
    Ok((lo.map(seconds), hi.map(|d| seconds(d) + 86400)))
}
pub(super) fn pagination(o: &Value) -> (usize, usize) {
    let offset = o["offset"].as_u64().unwrap_or(0).min(i32::MAX as u64) as usize;
    let limit = o["limit"].as_u64().unwrap_or(40).clamp(1, 200) as usize;
    (offset, limit)
}
pub(super) fn columns(v: &[(&str, &str)]) -> Value {
    json!(v
        .iter()
        .map(|(k, l)| json!({"key":k,"label":l}))
        .collect::<Vec<_>>())
}
pub(super) fn search(o: &Value) -> String {
    o["q"]
        .as_str()
        .unwrap_or("")
        .trim()
        .chars()
        .take(160)
        .collect::<String>()
        .to_lowercase()
}
fn page(
    o: &Value,
    cols: &[(&str, &str)],
    mut rows: Vec<Value>,
    summary: Value,
    note: &str,
    section: &str,
    charts: Vec<Value>,
    grain: Grain,
) -> Value {
    let q = search(o);
    if !q.is_empty() {
        rows.retain(|r| {
            cols.iter().any(|(k, _)| {
                r.get(*k)
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.to_lowercase().contains(&q))
            })
        })
    }
    let total = rows.len();
    let (offset, limit) = pagination(o);
    json!({"view":"technical","section":section,"columns":columns(cols),"total":total,"offset":offset,"limit":limit,"rows":rows.into_iter().skip(offset).take(limit).collect::<Vec<_>>(),"summary":summary,"note":note,"charts":charts,"grain":grain.key()})
}

#[derive(Clone, Copy)]
struct Spec {
    key: &'static str,
    label: &'static str,
    kind: &'static str,
    unit: &'static str,
    divisor: f64,
    group: &'static str,
    allow_zero: bool,
}
const fn s(
    key: &'static str,
    label: &'static str,
    kind: &'static str,
    unit: &'static str,
    divisor: f64,
    group: &'static str,
    allow_zero: bool,
) -> Spec {
    Spec {
        key,
        label,
        kind,
        unit,
        divisor,
        group,
        allow_zero,
    }
}
const FILE: &str = "AudioFileSelection";
const SETTINGS: &str = "AudioStreamingSettingsReport";
const DOWNLOAD: &str = "Download";
const SPECS: &[Spec] = &[
    s(
        "bitrate_bps",
        "選択ファイルのビットレート",
        FILE,
        "kbps",
        1000.,
        "bitrate",
        false,
    ),
    s(
        "wifi_bps",
        "Wi-Fi 有効な希望設定",
        SETTINGS,
        "kbps",
        1000.,
        "network",
        false,
    ),
    s(
        "cellular_bps",
        "モバイル 有効な希望設定",
        SETTINGS,
        "kbps",
        1000.,
        "network",
        false,
    ),
    s(
        "selected_wifi_bps",
        "Wi-Fi 選択設定",
        SETTINGS,
        "kbps",
        1000.,
        "network",
        false,
    ),
    s(
        "selected_cellular_bps",
        "モバイル 選択設定",
        SETTINGS,
        "kbps",
        1000.,
        "network",
        false,
    ),
    s(
        "target_bitrate_bps",
        "ファイル選択時の希望・目標",
        FILE,
        "kbps",
        1000.,
        "bitrate",
        false,
    ),
    s("cdn_bytes", "CDN 取得量", DOWNLOAD, "B", 1., "bytes", true),
    s(
        "cache_bytes",
        "キャッシュ取得量",
        DOWNLOAD,
        "B",
        1.,
        "bytes",
        true,
    ),
    s(
        "ap_bytes",
        "Spotify AP 取得量",
        DOWNLOAD,
        "B",
        1.,
        "bytes",
        true,
    ),
    s(
        "wifi_bytes",
        "Wi-Fi 回線での取得量",
        DOWNLOAD,
        "B",
        1.,
        "bytes",
        true,
    ),
    s(
        "carrier_bytes",
        "モバイル回線での取得量",
        DOWNLOAD,
        "B",
        1.,
        "bytes",
        true,
    ),
    s(
        "ethernet_bytes",
        "有線回線での取得量",
        DOWNLOAD,
        "B",
        1.,
        "bytes",
        true,
    ),
    s(
        "unknown_bytes",
        "不明回線での取得量",
        DOWNLOAD,
        "B",
        1.,
        "bytes",
        true,
    ),
    s(
        "download_ms",
        "ダウンロード総所要時間",
        DOWNLOAD,
        "ms",
        1.,
        "latency",
        true,
    ),
    s(
        "cdn_resolve_ms",
        "CDN URL解決所要時間",
        DOWNLOAD,
        "ms",
        1.,
        "latency",
        true,
    ),
    s(
        "transfer_ms",
        "機器間転送の所要時間",
        "ConnectTransferResult",
        "ms",
        1.,
        "latency",
        true,
    ),
    s(
        "resolve_ms",
        "音源解決の所要時間",
        "AudioResolve",
        "ms",
        1.,
        "latency",
        true,
    ),
    s(
        "stutter",
        "途切れの報告",
        "Stutter",
        "件",
        1.,
        "event",
        false,
    ),
    s(
        "playback_error",
        "再生エラー報告",
        "PlaybackError",
        "件",
        1.,
        "event",
        false,
    ),
    s(
        "fatal",
        "重大エラーフラグ",
        "PlaybackError",
        "件",
        1.,
        "flag",
        true,
    ),
    s(
        "retry",
        "再試行報告",
        "PlaybackRetry",
        "件",
        1.,
        "event",
        false,
    ),
];

#[derive(Default, Clone, Copy)]
struct Stat {
    present: u64,
    sum: f64,
    low: Option<f64>,
    high: Option<f64>,
}
impl Stat {
    fn add(&mut self, value: f64) {
        self.present += 1;
        self.sum += value;
        self.low = Some(self.low.map_or(value, |n| n.min(value)));
        self.high = Some(self.high.map_or(value, |n| n.max(value)))
    }
    fn mean(&self) -> Option<f64> {
        (self.present > 0).then(|| self.sum / self.present as f64)
    }
}
fn cat(metric: &str, val: Option<&str>) -> &'static str {
    let Some(v) = val else { return "未記録" };
    match (metric, v) {
        ("route", "speaker") => "スピーカー",
        ("route", "headphones") => "ヘッドホン",
        ("route", "bluetooth") => "Bluetooth",
        ("route", "airplay") => "AirPlay",
        ("route", "usb") => "USB",
        ("route", "hdmi") => "HDMI",
        ("route", "car") => "車載",
        ("connection", "wifi") => "Wi-Fi",
        ("connection", "cellular") => "モバイル回線",
        ("connection", "ethernet") => "有線LAN",
        ("result", "success") => "成功",
        ("result", "failure") => "失敗",
        ("wifi_mode" | "cellular_mode", "automatic") => "自動",
        ("wifi_mode" | "cellular_mode", "unset") => "未設定",
        ("wifi_mode" | "cellular_mode", "fixed") => "固定値",
        ("platform", "windows") => "Windows",
        ("platform", "macos") => "macOS",
        ("platform", "linux") => "Linux",
        ("platform", "android") => "Android",
        ("platform", "ios") => "iOS",
        ("platform", "web") => "Web",
        (_, _) => "その他（匿名分類）",
    }
}
const CATS: &[(&str, &str, &str, &str)] = &[
    ("route", "出力経路", "AudioRouteSegmentEnd", "routes"),
    ("wifi_mode", "Wi-Fi 設定モード", SETTINGS, "network"),
    ("cellular_mode", "モバイル設定モード", SETTINGS, "network"),
    ("connection", "接続方式", "ConnectionInfo", "devices"),
    (
        "result",
        "機器間転送結果",
        "ConnectTransferResult",
        "devices",
    ),
];
#[derive(Default)]
struct Data {
    sources: BTreeMap<String, u64>,
    stats: BTreeMap<&'static str, Stat>,
    // Aggregated bins only. No raw event times, identifiers, or URI are returned.
    periods: BTreeMap<(Option<NaiveDate>, &'static str), (u64, Stat)>,
    ranges: BTreeMap<String, DateRange>,
    classes: BTreeMap<(&'static str, &'static str), u64>,
    distributions: Distributions,
}
struct Event {
    date: Option<NaiveDate>,
    kind: String,
    id: i64,
    nums: BTreeMap<String, f64>,
    cats: BTreeMap<String, String>,
}
impl Data {
    fn consume(&mut self, e: Event, trend: bool, grain: Grain) {
        *self.sources.entry(e.kind.clone()).or_default() += 1;
        self.ranges.entry(e.kind.clone()).or_default().add(e.date);
        self.distributions.add_event(&e, grain);
        for sp in SPECS.iter().filter(|sp| sp.kind == e.kind) {
            let n = e
                .nums
                .get(sp.key)
                .copied()
                .filter(|n| {
                    n.is_finite()
                        && n.fract() == 0.
                        && (sp.group != "bitrate" && sp.group != "network" || *n <= 100_000_000.)
                        && (sp.group != "bytes" || *n <= (1_u64 << 48) as f64)
                        && (sp.group != "latency" || *n <= 604_800_000.)
                        && (*n > 0. || (sp.allow_zero && *n == 0.))
                        && (sp.group != "flag" || *n == 0. || *n == 1.)
                        && (sp.group != "event" || *n == 1.)
                })
                .map(|n| n / sp.divisor);
            if let Some(n) = n {
                self.stats.entry(sp.key).or_default().add(n);
            }
            if trend {
                let (base, st) = self
                    .periods
                    .entry((e.date.and_then(|d| grain.bucket(d)), sp.key))
                    .or_default();
                *base += 1;
                if let Some(n) = n {
                    st.add(n)
                }
            }
        }
        for &(metric, _, kind, _) in CATS.iter().filter(|x| x.2 == e.kind) {
            let _ = kind;
            let val = e.cats.get(metric).map(String::as_str);
            *self.classes.entry((metric, cat(metric, val))).or_default() += 1;
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Grain {
    Day,
    Week,
    Month,
}
impl Grain {
    fn parse(o: &Value) -> Result<Self, String> {
        match o.get("grain") {
            None | Some(Value::Null) => Ok(Self::Month),
            Some(Value::String(x)) if x == "month" => Ok(Self::Month),
            Some(Value::String(x)) if x == "day" => Ok(Self::Day),
            Some(Value::String(x)) if x == "week" => Ok(Self::Week),
            _ => Err("時間粒度は day / week / month のいずれかです。".into()),
        }
    }
    fn key(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Day => "記録日（JST）",
            Self::Week => "週の開始日（月曜・JST）",
            Self::Month => "記録月（JST）",
        }
    }
    fn bucket(self, d: NaiveDate) -> Option<NaiveDate> {
        match self {
            Self::Day => Some(d),
            Self::Week => d.checked_sub_days(Days::new(d.weekday().num_days_from_monday() as u64)),
            Self::Month => d.with_day(1),
        }
    }
    fn prev(self, d: NaiveDate) -> Option<NaiveDate> {
        match self {
            Self::Day => d.pred_opt(),
            Self::Week => d.checked_sub_days(Days::new(7)),
            Self::Month => d.pred_opt()?.with_day(1),
        }
    }
    fn label_date(self, d: NaiveDate) -> String {
        match self {
            Self::Month => d.format("%Y-%m").to_string(),
            _ => d.format("%Y-%m-%d").to_string(),
        }
    }
    fn distance(self, lo: NaiveDate, hi: NaiveDate) -> u64 {
        match self {
            Self::Day => (hi - lo).num_days().max(0) as u64 + 1,
            Self::Week => (hi - lo).num_days().max(0) as u64 / 7 + 1,
            Self::Month => {
                ((hi.year() - lo.year()) as i64 * 12 + hi.month0() as i64 - lo.month0() as i64)
                    .max(0) as u64
                    + 1
            }
        }
    }
}
fn jst_date(ts: i64) -> Option<NaiveDate> {
    let date = chrono::DateTime::from_timestamp(ts.checked_add(32400)?, 0)?.date_naive();
    (1..=9999).contains(&date.year()).then_some(date)
}
#[derive(Clone, Copy, Default)]
struct DateRange {
    first: Option<NaiveDate>,
    last: Option<NaiveDate>,
}
impl DateRange {
    fn add(&mut self, d: Option<NaiveDate>) {
        if let Some(d) = d {
            self.first = Some(self.first.map_or(d, |x| x.min(d)));
            self.last = Some(self.last.map_or(d, |x| x.max(d)));
        }
    }
    fn merge(&mut self, r: Self) {
        self.add(r.first);
        self.add(r.last);
    }
    fn json(self) -> Value {
        json!({"observedFrom":self.first.map(|d|d.to_string()),"observedTo":self.last.map(|d|d.to_string())})
    }
}
const ALL_KINDS:&str="'AudioFileSelection','AudioStreamingSettingsReport','Download','AudioRouteSegmentEnd','ConnectionInfo','ConnectTransferResult','AudioResolve','Stutter','PlaybackError','PlaybackRetry','Download'";
fn kinds(section: &str, selected: Option<&Spec>) -> String {
    match section {
        "network" => format!("'{SETTINGS}','{DOWNLOAD}'"),
        "routes" => "'AudioRouteSegmentEnd'".into(),
        "devices" => "'ConnectionInfo','ConnectTransferResult'".into(),
        "quality" => {
            "'ConnectTransferResult','AudioResolve','Stutter','PlaybackError','PlaybackRetry','Download'"
                .into()
        }
        "series" if selected.is_some() => format!("'{}'", selected.unwrap().kind),
        _ => ALL_KINDS.into(),
    }
}
fn window(lo: Option<i64>, hi: Option<i64>) -> (i64, i64) {
    (lo.unwrap_or(i64::MIN), hi.unwrap_or(i64::MAX))
}
struct Inventory {
    count: u64,
    files: u64,
    settings: u64,
    range: DateRange,
}
fn inventory(c: &Connection, lo: Option<i64>, hi: Option<i64>) -> Result<Inventory, String> {
    let sql=format!("SELECT kind,COUNT(DISTINCT event_id),min(ts),max(ts) FROM tech WHERE ts>=?1 AND ts<?2 AND kind IN ({ALL_KINDS}) GROUP BY kind");
    let mut stmt = c.prepare(&sql).map_err(failure)?;
    let (lo, hi) = window(lo, hi);
    let mut rows = stmt.query(params![lo, hi]).map_err(failure)?;
    let mut inv = Inventory {
        count: 0,
        files: 0,
        settings: 0,
        range: DateRange::default(),
    };
    while let Some(r) = rows.next().map_err(failure)? {
        let k: String = r.get(0).map_err(failure)?;
        let n: u64 = r.get(1).map_err(failure)?;
        inv.count += n;
        match k.as_str() {
            FILE => inv.files = n,
            SETTINGS => inv.settings = n,
            _ => {}
        }
        inv.range.add(jst_date(r.get(2).map_err(failure)?));
        inv.range.add(jst_date(r.get(3).map_err(failure)?));
    }
    Ok(inv)
}
fn read(
    c: &Connection,
    lo: Option<i64>,
    hi: Option<i64>,
    trend: bool,
    grain: Grain,
    section: &str,
    selected: Option<&Spec>,
) -> Result<Data, String> {
    // Fold by original event key, not timestamp. A static allow-list of event families
    // limits SQLite work for each view; min/max date bounds remain indexable.
    let sql = format!(
        "SELECT event_id,kind,min(ts),metric,
        CASE WHEN COUNT(DISTINCT value)=1 THEN MIN(value) END,
        CASE WHEN COUNT(DISTINCT category)=1 THEN MIN(category) END
        FROM tech WHERE ts>=?1 AND ts<?2 AND kind IN ({})
        GROUP BY event_id,kind,metric ORDER BY event_id,kind",
        kinds(section, selected)
    );
    let mut stmt = c.prepare(&sql).map_err(failure)?;
    let (lo, hi) = window(lo, hi);
    let mut rows = stmt.query(params![lo, hi]).map_err(failure)?;
    let mut d = Data::default();
    if kinds(section, selected).contains(FILE) {
        d.distributions =
            Distributions::with_rates(distributions::top_rates(c, lo, hi).map_err(failure)?);
    }
    let mut last: Option<Event> = None;
    while let Some(row) = rows.next().map_err(failure)? {
        let id: i64 = row.get(0).map_err(failure)?;
        let kind: String = row.get(1).map_err(failure)?;
        if !last.as_ref().is_some_and(|e| e.id == id && e.kind == kind) {
            if let Some(e) = last.take() {
                d.consume(e, trend, grain)
            }
            last = Some(Event {
                id,
                kind,
                date: jst_date(row.get(2).map_err(failure)?),
                nums: BTreeMap::new(),
                cats: BTreeMap::new(),
            });
        }
        let e = last.as_mut().unwrap();
        let m: String = row.get(3).map_err(failure)?;
        if let Some(n) = row.get::<_, Option<f64>>(4).map_err(failure)? {
            e.nums.insert(m.clone(), n);
        }
        if let Some(v) = row.get::<_, Option<String>>(5).map_err(failure)? {
            e.cats.insert(m, v);
        }
    }
    if let Some(e) = last {
        d.consume(e, trend, grain)
    }
    Ok(d)
}
fn statrow(sp: &Spec, st: Stat, base: u64) -> Value {
    let additive = matches!(sp.group, "bytes" | "flag" | "event");
    json!({"metric":sp.label,"metric_key":sp.key,"source":sp.kind,"unit":sp.unit,
        "mean":if matches!(sp.group,"flag"|"event"){None}else{st.mean()},"min":if !matches!(sp.group,"flag"|"event"){st.low}else{None},"max":if !matches!(sp.group,"flag"|"event"){st.high}else{None},
        "sum":if additive && st.present>0{Some(st.sum)}else{None},"observed":st.present,"eligible":base,"missing":base-st.present})
}
fn classes(d: &Data, part: &str) -> Vec<Value> {
    let mut rows = Vec::new();
    for &(key, label, kind, _) in CATS.iter().filter(|x| x.3 == part) {
        let denom = d.sources.get(kind).copied().unwrap_or(0);
        let absent = d.classes.get(&(key, "未記録")).copied().unwrap_or(0);
        for (&(m, category), &n) in &d.classes {
            if m == key {
                rows.push(
                    json!({"metric":label,"metric_key":key,"source":kind,"category":category,"unit":"件","sum":n,
                "eligible":denom,"observed":denom-absent,"missing":absent}),
                );
            }
        }
    }
    rows
}
const NUMCOLS: &[(&str, &str)] = &[
    ("metric", "指標"),
    ("source", "根拠イベント"),
    ("unit", "単位"),
    ("mean", "平均"),
    ("min", "最小"),
    ("max", "最大"),
    ("sum", "合計"),
    ("observed", "観測数"),
    ("eligible", "対象件数"),
    ("missing", "欠測"),
];
const CATCOLS: &[(&str, &str)] = &[
    ("metric", "指標"),
    ("category", "分類"),
    ("sum", "件数"),
    ("observed", "分類記録あり"),
    ("eligible", "対象件数"),
    ("missing", "全体の欠測"),
    ("source", "根拠"),
];

const CHART_LIMIT: usize = 200;
fn spec(key: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|s| s.key == key)
}
fn total(d: &Data, sp: &Spec) -> (u64, Stat) {
    (
        d.sources.get(sp.kind).copied().unwrap_or(0),
        d.stats.get(sp.key).copied().unwrap_or_default(),
    )
}
fn additive(sp: &Spec) -> bool {
    matches!(sp.group, "bytes" | "flag" | "event")
}
fn point(label: &str, sp: &Spec, base: u64, stat: Stat, scale: f64) -> Value {
    let v = if additive(sp) {
        (stat.present > 0).then(|| stat.sum / scale)
    } else {
        stat.mean().map(|n| n / scale)
    };
    let min = if matches!(sp.group, "flag" | "event") {
        None
    } else {
        stat.low.map(|n| n / scale)
    };
    let max = if matches!(sp.group, "flag" | "event") {
        None
    } else {
        stat.high.map(|n| n / scale)
    };
    json!({"label":label,"value":v,"observed":stat.present,"eligible":base,"missing":base-stat.present,"min":min,"max":max,"metric_key":sp.key,"source":sp.kind})
}
fn spec_range(d: &Data, specs: &[&Spec]) -> DateRange {
    let mut r = DateRange::default();
    for sp in specs {
        if let Some(x) = d.ranges.get(sp.kind) {
            r.merge(*x)
        }
    }
    r
}
fn bar(
    d: &Data,
    keys: &[&str],
    id: &str,
    title: &str,
    unit: &str,
    scale: f64,
    note: &str,
) -> Option<Value> {
    let specs = keys.iter().filter_map(|k| spec(k)).collect::<Vec<_>>();
    if !specs.iter().any(|sp| total(d, sp).0 > 0) {
        return None;
    }
    let points = specs
        .iter()
        .map(|sp| {
            let (n, st) = total(d, sp);
            point(sp.label, sp, n, st, scale)
        })
        .collect::<Vec<_>>();
    Some(
        json!({"id":id,"title":title,"kind":"bar","unit":unit,"note":note,"truncated":false,"observedRange":spec_range(d,&specs).json(),
          "series":[{"key":id,"label":title,"points":points}]}),
    )
}
fn line(
    d: &Data,
    keys: &[&str],
    grain: Grain,
    id: &str,
    title: &str,
    unit: &str,
    note: &str,
) -> Option<Value> {
    let specs = keys.iter().filter_map(|k| spec(k)).collect::<Vec<_>>();
    let dates = spec_range(d, &specs);
    let first = grain.bucket(dates.first?)?;
    let last = grain.bucket(dates.last?)?;
    let count = grain.distance(first, last);
    let mut ticks = Vec::new();
    let mut at = last;
    for _ in 0..CHART_LIMIT {
        ticks.push(at);
        if at <= first {
            break;
        }
        let Some(prev) = grain.prev(at) else { break };
        at = prev;
    }
    ticks.reverse();
    let from = grain.label_date(*ticks.first()?);
    let to = grain.label_date(*ticks.last()?);
    let series = specs
        .iter()
        .map(|sp| {
            json!({"key":sp.key,"label":sp.label,
      "points":ticks.iter().map(|&day|{
          let (base,stat)=d.periods.get(&(Some(day),sp.key)).copied().unwrap_or_default();
          point(&grain.label_date(day),sp,base,stat,1.)
      }).collect::<Vec<_>>() })
        })
        .collect::<Vec<_>>();
    let truncated = count > ticks.len() as u64;
    let range_note = if truncated {
        format!("全{count}期間のうち直近{}期間（{from}〜{to}）を表示。古い期間は開始・終了日を指定してください。",ticks.len())
    } else {
        format!("{from}〜{to}（{}期間）。", ticks.len())
    };
    Some(
        json!({"id":id,"title":title,"kind":"line","unit":unit,"series":series,"truncated":truncated,
      "range":{"from":from,"to":to,"totalPeriods":count,"shownPeriods":ticks.len()},"observedRange":dates.json(),
      "note":format!("{note} {range_note} 日付フィルター内の記録だけを集計するため、両端の週・月は途中から／途中までの場合があります。空白は値が未記録、0は有効なゼロ値です。"),
      "noteParts":[localized::part(note),localized::dynamic(if truncated {"data.tech.lineTruncated"}else{"data.tech.lineRange"},json!({"from":from,"to":to,"total":count,"shown":ticks.len()}),&range_note),localized::part("日付フィルター内の記録だけを集計するため、両端の週・月は途中から／途中までの場合があります。空白は値が未記録、0は有効なゼロ値です。")],"noteSeparator":" "}),
    )
}
fn category_chart(
    rows: &[Value],
    key: &str,
    id: &str,
    title: &str,
    note: &str,
    dates: DateRange,
) -> Option<Value> {
    let points=rows.iter().filter(|r|r["metric_key"]==key).map(|r|json!({"label":r["category"],"value":r["sum"],
        "observed":r["observed"],"eligible":r["eligible"],"missing":r["missing"],"source":r["source"]})).collect::<Vec<_>>();
    if points.is_empty() {
        return None;
    }
    Some(
        json!({"id":id,"title":title,"kind":"bar","unit":"件","truncated":false,"observedRange":dates.json(),"note":note,
      "series":[{"key":id,"label":title,"points":points}]}),
    )
}
const FILE_KEYS: &[&str] = &["bitrate_bps", "target_bitrate_bps"];
const WIFI_KEYS: &[&str] = &["wifi_bps", "selected_wifi_bps"];
const MOBILE_KEYS: &[&str] = &["cellular_bps", "selected_cellular_bps"];
const DOWNLOAD_KEYS: &[&str] = &["cdn_bytes", "cache_bytes", "ap_bytes"];
const NETWORK_BYTES_KEYS: &[&str] = &[
    "wifi_bytes",
    "carrier_bytes",
    "ethernet_bytes",
    "unknown_bytes",
];
const DOWNLOAD_LATENCY_KEYS: &[&str] = &["download_ms", "cdn_resolve_ms"];
const LATENCY_KEYS: &[&str] = &["resolve_ms", "transfer_ms"];
const INCIDENT_KEYS: &[&str] = &["stutter", "playback_error", "retry", "fatal"];
const FILE_NOTE:&str="ファイル選択イベントごとの平均。選択ファイルと希望・目標は別記録です。再生中の実測速度・聴感の評価ではありません。";
const SETTINGS_NOTE:&str="回線別の設定報告値を比較します。有効な希望設定と固定選択値は独立した観測数。自動・未設定を0 kbpsにはしません。";
const CAT_NOTE:&str="分類別の記録件数です。共通の対象件数・有効分類数・欠測数を各棒に表示。未記録は分類が無かった件数です。";
fn chart_range(d: &Data, k: &str) -> DateRange {
    d.ranges.get(k).copied().unwrap_or_default()
}

const BPS_DIST_NOTE:&str="ファイル選択時のビットレート記録（選択ファイル値と希望・目標を区別、bpsをkbpsへ換算）を集計します。指定期間の選択・目標の合算頻度上位6値を固定し、残りはその他。再生中の実測速度や可聴音質の判定ではありません。";
fn push_file_composition(
    d: &Data,
    grain: Grain,
    metric: &str,
    push: &mut impl FnMut(Option<Value>),
) {
    if let Some(dist) = d.distributions.get(metric) {
        let (id, title) = if metric == "target_bitrate_bps" {
            (
                "file-target-composition",
                "希望・目標ビットレートの構成推移",
            )
        } else {
            ("file-composition", "選択ファイルのビットレート構成推移")
        };
        push(dist.time(metric, id, title, grain, BPS_DIST_NOTE));
    }
    push(d.distributions.compare_rates());
    if let Some(file) = d.distributions.get("bitrate_bps") {
        push(file.by_platform(
            "bitrate_bps",
            "file-platform-composition",
            "技術OS別の選択ビットレート構成",
            BPS_DIST_NOTE,
        ));
    }
}
fn push_dist(
    d: &Data,
    key: &str,
    id: &str,
    title: &str,
    grain: Grain,
    note: &str,
    push: &mut impl FnMut(Option<Value>),
) {
    if let Some(dist) = d.distributions.get(key) {
        push(dist.time(key, id, title, grain, note))
    }
}

pub fn query(c: &Connection, o: &Value) -> Answer {
    let section = match o.get("section") {
        None | Some(Value::Null) => "metrics",
        Some(Value::String(x)) => x.as_str(),
        _ => return Err("技術分析の表示区分が正しくありません。".into()),
    };
    if !matches!(
        section,
        "metrics" | "series" | "network" | "routes" | "devices" | "quality"
    ) {
        return Err("技術分析の表示区分が正しくありません。".into());
    }
    let grain = Grain::parse(o)?;
    let selected = if section == "series" {
        match o.get("metric") {
            None | Some(Value::Null) => None,
            Some(Value::String(x)) if x.is_empty() => None,
            Some(Value::String(x)) => Some(spec(x).ok_or("技術系列の指標が正しくありません。")?),
            _ => return Err("技術系列の指標が正しくありません。".into()),
        }
    } else {
        None
    };
    let (lo, hi) = bounds(o)?;
    let mut d = read(
        c,
        lo,
        hi,
        matches!(section, "series" | "quality"),
        grain,
        section,
        selected,
    )?;
    let inv = inventory(c, lo, hi)?;
    let recorded = match (inv.range.first, inv.range.last) {
        (Some(a), Some(b)) => format!("{a} 〜 {b}"),
        _ => "記録なし".into(),
    };
    let summary = json!([{"label":"指定期間の対象技術イベント","value":inv.count,"unit":"件"},{"label":"ファイル選択","value":inv.files,"unit":"件"},{"label":"回線設定レポート","value":inv.settings,"unit":"件"},{"label":"技術イベントの記録日（JST）","value":recorded}]);
    let mut cols = NUMCOLS.to_vec();
    let mut rows = Vec::new();
    let mut charts = Vec::new();
    let mut push = |chart: Option<Value>| {
        if let Some(ch) = chart {
            charts.push(ch)
        }
    };
    let note = match section {
        "series" => {
            cols.insert(0, ("period", grain.label()));
            for ((date, key), (n, stat)) in &d.periods {
                let Some(sp) = spec(key) else { continue };
                if let Some(selected) = selected {
                    if selected.key != *key {
                        continue;
                    }
                } else if !matches!(sp.group, "bitrate" | "network") {
                    continue;
                }
                let mut r = statrow(sp, *stat, *n);
                let label = date
                    .map(|d| grain.label_date(d))
                    .unwrap_or("日付不明".into());
                r["period"] = json!(label);
                r["month"] = json!(label);
                rows.push(r);
            }
            if selected.is_none() || selected.is_some_and(|sp| FILE_KEYS.contains(&sp.key)) {
                push_file_composition(
                    &d,
                    grain,
                    selected.map_or("bitrate_bps", |sp| sp.key),
                    &mut push,
                );
            }
            match selected.map(|sp| sp.key) {
                None => {
                    push(line(
                        &d,
                        FILE_KEYS,
                        grain,
                        "file",
                        "ファイル選択のビットレート",
                        "kbps",
                        FILE_NOTE,
                    ));
                    push(line(
                        &d,
                        WIFI_KEYS,
                        grain,
                        "wifi",
                        "Wi-Fiの希望・選択設定",
                        "kbps",
                        SETTINGS_NOTE,
                    ));
                    push(line(
                        &d,
                        MOBILE_KEYS,
                        grain,
                        "mobile",
                        "モバイルの希望・選択設定",
                        "kbps",
                        SETTINGS_NOTE,
                    ));
                }
                Some(k) if FILE_KEYS.contains(&k) => push(line(
                    &d,
                    FILE_KEYS,
                    grain,
                    "file",
                    "ファイル選択のビットレート",
                    "kbps",
                    FILE_NOTE,
                )),
                Some(k) if WIFI_KEYS.contains(&k) => push(line(
                    &d,
                    WIFI_KEYS,
                    grain,
                    "wifi",
                    "Wi-Fiの希望・選択設定",
                    "kbps",
                    SETTINGS_NOTE,
                )),
                Some(k) if MOBILE_KEYS.contains(&k) => push(line(
                    &d,
                    MOBILE_KEYS,
                    grain,
                    "mobile",
                    "モバイルの希望・選択設定",
                    "kbps",
                    SETTINGS_NOTE,
                )),
                Some(k) => {
                    let sp = spec(k).unwrap();
                    let note=match sp.group{
                    "bytes"=>"各期間にログの値があるDownloadイベントの取得量合計。経路別と回線別は別の分類軸で、全通信量・実効速度を推計しません。",
                    "event"|"flag"=>"記録された報告件数または有効な重大フラグの合計。報告がないことを障害ゼロとはみなしません。",
                    _=>"ログに記録された所要時間のイベント平均。遅延の原因は分かりません。"
                };
                    push(line(&d, &[k], grain, k, sp.label, sp.unit, note));
                }
            }
            "JSTの日・週（月曜開始）・月別。表は選択指標、グラフは関連する独立指標も比較します。平均は有効値イベントを等しい重みで計算。日付指定外の値を補いません。"
        }
        "network" => {
            cols.insert(1, ("category", "分類"));
            for sp in SPECS
                .iter()
                .filter(|sp| matches!(sp.group, "network" | "bytes"))
            {
                let (n, st) = total(&d, sp);
                if n > 0 {
                    rows.push(statrow(sp, st, n))
                }
            }
            rows.extend(classes(&d, section));
            push_dist(
                &d,
                "wifi_mode",
                "wifi-mode-composition",
                "Wi-Fi設定モードの構成推移",
                grain,
                "回線設定レポートのモード。自動・未設定は固定選択値とは別です。",
                &mut push,
            );
            push_dist(
                &d,
                "cellular_mode",
                "mobile-mode-composition",
                "モバイル設定モードの構成推移",
                grain,
                "回線設定レポートのモード。自動・未設定は固定選択値とは別です。",
                &mut push,
            );
            push(bar(
                &d,
                &[
                    "wifi_bps",
                    "selected_wifi_bps",
                    "cellular_bps",
                    "selected_cellular_bps",
                ],
                "settings",
                "回線別の希望・固定選択設定",
                "kbps",
                1.,
                SETTINGS_NOTE,
            ));
            push(bar(&d,DOWNLOAD_KEYS,"download","Downloadの経路別取得量","MiB",1048576.,"記録の合計。1 MiB=1,048,576 B。欠測があれば一部の取得イベントだけの合計です。Spotify APはSpotifyのアクセスポイントで、Wi-Fiのアクセスポイントを指しません。経路別の値を回線別と同一視しません。"));
            if NETWORK_BYTES_KEYS
                .iter()
                .any(|k| total(&d, spec(k).unwrap()).1.present > 0)
            {
                push(bar(&d,NETWORK_BYTES_KEYS,"download-network","Downloadの回線別取得量","MiB",1048576.,"各回線の取得バイトフィールドの記録合計（1 MiB=1,048,576 B）。未記録は0にしません。CDN・キャッシュ等とは別の分類軸なので足し合わせません。"));
            }
            push(category_chart(
                &rows,
                "wifi_mode",
                "wifi-mode",
                "Wi-Fi 設定モード",
                CAT_NOTE,
                chart_range(&d, SETTINGS),
            ));
            push(category_chart(
                &rows,
                "cellular_mode",
                "mobile-mode",
                "モバイル 設定モード",
                CAT_NOTE,
                chart_range(&d, SETTINGS),
            ));
            "Wi-Fi・モバイルは別々の設定項目です。Downloadの回線別取得量は各回線の記録値を使用し、経路別の取得量と混同・合算しません。旧形式等で回線別の項目が未記録なら回線別図は表示しません。実測0 Bは有効。自動・未設定を0 kbpsとして平均しません。"
        }
        "routes" => {
            cols = CATCOLS.to_vec();
            rows = classes(&d, section);
            push_dist(
                &d,
                "route",
                "route-composition",
                "出力経路の構成推移",
                grain,
                "出力区間終了ログの経路分類の件数構成。利用時間・機器台数ではありません。",
                &mut push,
            );
            if let Some(dist) = d.distributions.get("route") {
                push(dist.by_platform(
                    "route",
                    "route-platform-composition",
                    "技術OS別の出力経路構成",
                    "出力区間終了ログの分類件数。",
                ));
            }
            push(category_chart(
                &rows,
                "route",
                "routes",
                "出力経路の記録件数",
                CAT_NOTE,
                chart_range(&d, "AudioRouteSegmentEnd"),
            ));
            "出力区間終了で報告された経路の件数です。接続時間、実際に届いた先、機器名、台数は分かりません。"
        }
        "devices" => {
            cols = CATCOLS.to_vec();
            rows = classes(&d, section);
            let (lo, hi) = window(lo, hi);
            let mut stmt=c.prepare("SELECT platform,count(*),min(ts),max(ts) FROM history WHERE ts>=?1 AND ts<?2 GROUP BY platform,date(ts,'unixepoch','+9 hours')").map_err(failure)?;
            let hosts = stmt
                .query_map(params![lo, hi], |r| {
                    Ok((
                        r.get::<_, Option<String>>(0)?,
                        r.get::<_, u64>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                    ))
                })
                .map_err(failure)?;
            let mut counts: BTreeMap<&str, u64> = BTreeMap::new();
            let mut n = 0;
            let mut dates = DateRange::default();
            for r in hosts {
                let (p, count, a, b) = r.map_err(failure)?;
                n += count;
                d.distributions
                    .add_history_platform(jst_date(a), grain, p.as_deref(), count);
                *counts.entry(cat("platform", p.as_deref())).or_default() += count;
                dates.add(jst_date(a));
                dates.add(jst_date(b))
            }
            let missing = counts.get("未記録").copied().unwrap_or(0);
            for (k, num) in counts {
                rows.push(json!({"metric":"履歴の端末種別","metric_key":"platform","category":k,"unit":"件","sum":num,"observed":n-missing,"eligible":n,"missing":missing,"source":"主履歴"}))
            }
            push_dist(
                &d,
                "platform",
                "platform-composition",
                "主履歴のOS構成推移",
                grain,
                "主履歴の記録件数。端末台数ではありません。技術ログと結合しません。",
                &mut push,
            );
            push_dist(
                &d,
                "connection",
                "connection-composition",
                "接続方式の構成推移",
                grain,
                "ConnectionInfoの分類件数。通信量・接続時間とは別です。",
                &mut push,
            );
            if let Some(dist) = d.distributions.get("connection") {
                push(dist.by_platform(
                    "connection",
                    "connection-platform-composition",
                    "技術OS別の接続方式構成",
                    "ConnectionInfoの分類件数。",
                ));
            }
            push_dist(
                &d,
                "result",
                "transfer-composition",
                "機器間転送結果の構成推移",
                grain,
                "ConnectTransferResultの分類件数。",
                &mut push,
            );
            push(category_chart(
                &rows,
                "platform",
                "platform",
                "主履歴の端末種別",
                CAT_NOTE,
                dates,
            ));
            push(category_chart(
                &rows,
                "connection",
                "connection",
                "接続方式の記録件数",
                CAT_NOTE,
                chart_range(&d, "ConnectionInfo"),
            ));
            push(category_chart(
                &rows,
                "result",
                "transfer",
                "機器間転送結果の記録件数",
                CAT_NOTE,
                chart_range(&d, "ConnectTransferResult"),
            ));
            "端末種別は主履歴件数。接続方式・機器間転送結果はそれぞれ別の技術ログ件数です。端末台数ではなく、同時刻やプラットフォームだけでログ同士を結びつけません。端末固有名・IP・位置は表示しません。"
        }
        "quality" => {
            for sp in SPECS
                .iter()
                .filter(|sp| matches!(sp.group, "latency" | "flag" | "event"))
            {
                let (n, st) = total(&d, sp);
                if n > 0 {
                    rows.push(statrow(sp, st, n))
                }
            }
            push(line(&d,LATENCY_KEYS,grain,"latency","音源解決・機器間転送の所要時間","ms","所要時間のイベント平均を別系列で表示。異なる種類の処理時間であり、合算や待ち時間の推計はしません。"));
            if DOWNLOAD_LATENCY_KEYS
                .iter()
                .any(|k| total(&d, spec(k).unwrap()).1.present > 0)
            {
                push(line(&d,DOWNLOAD_LATENCY_KEYS,grain,"download-latency","ダウンロード・CDN URL解決の所要時間","ms","Downloadログに記録された所要時間の平均。異なる処理時間を合算したり再生の待ち時間とはみなしません。"));
            }
            push(line(&d,INCIDENT_KEYS,grain,"incidents","途切れ・再生エラー・再試行の報告件数","件","重大フラグは再生エラーの一部です。報告件数は障害率ではなく該当ログの無い期間を障害ゼロともみなしません。各系列は異なるイベント種類、足し合わせません。"));
            "解決・転送の所要時間は別処理の値。途切れ、再生エラー、再試行は報告件数で、重大フラグは記録された有効な0・1の合計です。全再生を分母にした障害率、待ち時間、発生原因は分かりません。"
        }
        _ => {
            for sp in SPECS {
                let (n, st) = total(&d, sp);
                if n > 0 {
                    rows.push(statrow(sp, st, n));
                }
            }
            push_file_composition(&d, grain, "bitrate_bps", &mut push);
            push(bar(
                &d,
                FILE_KEYS,
                "file-overview",
                "選択ファイルと目標のビットレート",
                "kbps",
                1.,
                FILE_NOTE,
            ));
            push(bar(&d,LATENCY_KEYS,"latency-overview","記録された所要時間の平均","ms",1.,"音源解決と機器間転送は異なる処理。平均は個々の有効な観測から計算。合算や因果関係の推測をしません。"));
            "各指標の対象件数はその技術イベントの件数。kbpsは1,000 bpsです。ログ上の選択ファイルや設定値と、再生中の実測速度・聴こえた音質は別物です。"
        }
    };
    let suffix="グラフは日付フィルター内の集計で、表の文字検索とページ移動には左右されません。各値に観測数・対象件数・欠測を添えます。技術OS別の図は同一イベントにOS分類があるときのみ表示します。未取得・旧形式の場合は主履歴OSで補完しません。";
    let mut result = page(
        o,
        &cols,
        rows,
        summary,
        &format!("{note} {suffix}"),
        section,
        charts,
        grain,
    );
    result["noteParts"] = json!([localized::part(note), localized::part(suffix)]);
    result["noteSeparator"] = json!(" ");
    localized::annotate(&mut result, true);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE tech(event_id INT,ts INT,kind TEXT,metric TEXT,value REAL,category TEXT,uri TEXT);CREATE TABLE history(ts INT,platform TEXT);").unwrap();
        c
    }
    fn e(c: &Connection, id: i64, ts: i64, k: &str, m: &str, v: Option<f64>, cat: Option<&str>) {
        c.execute(
            "INSERT INTO tech(event_id,ts,kind,metric,value,category) VALUES(?,?,?,?,?,?)",
            params![id, ts, k, m, v, cat],
        )
        .unwrap();
    }
    fn row<'a>(v: &'a Value, key: &str) -> &'a Value {
        v["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["metric_key"] == key)
            .unwrap()
    }
    #[test]
    fn observations_not_rows_distinguish_zero_and_missing() {
        let c = setup();
        for (id, k) in [
            (1, FILE),
            (2, FILE),
            (3, FILE),
            (4, DOWNLOAD),
            (5, DOWNLOAD),
        ] {
            e(&c, id, 0, k, "event", Some(1.), None);
        }
        for b in [160000., 160000.] {
            e(&c, 1, 0, FILE, "bitrate_bps", Some(b), None)
        }
        // A conflicting pair on one original event is not averaged.
        for b in [96000., 128000.] {
            e(&c, 2, 0, FILE, "bitrate_bps", Some(b), None)
        }
        e(&c, 4, 0, DOWNLOAD, "cache_bytes", Some(0.), None);
        let m = query(&c, &json!({})).unwrap();
        let a = row(&m, "bitrate_bps");
        assert_eq!(
            (
                a["mean"].as_f64(),
                a["observed"].as_i64(),
                a["eligible"].as_i64(),
                a["missing"].as_i64()
            ),
            (Some(160.), Some(1), Some(3), Some(2))
        );
        let d = row(&m, "cache_bytes");
        assert_eq!(d["sum"].as_f64(), Some(0.));
        assert_eq!(d["missing"], 1);
        let ap = row(&m, "ap_bytes");
        assert!(ap["sum"].is_null() && ap["mean"].is_null());
    }
    #[test]
    fn date_bounds_are_jst_and_monthly_axes_do_not_mix_units() {
        let c = setup();
        e(&c, 1, -32401, FILE, "bitrate_bps", Some(96000.), None);
        e(&c, 2, -32400, FILE, "bitrate_bps", Some(160000.), None);
        e(
            &c,
            3,
            -32400 + 86400,
            FILE,
            "bitrate_bps",
            Some(320000.),
            None,
        );
        let m=query(&c,&json!({"from":"1970-01-01","to":"1970-01-01","section":"series","metric":"bitrate_bps"})).unwrap();
        assert_eq!(m["total"], 1);
        let a = &m["rows"][0];
        assert_eq!(a["month"], "1970-01");
        assert_eq!(a["mean"].as_f64(), Some(160.));
        assert!(query(&c, &json!({"from":"2024-02-30"})).is_err());
        assert!(query(&c, &json!({"from":"2024-02-02","to":"2024-01-02"})).is_err());
    }
    #[test]
    fn independent_event_families_never_leak_private_strings() {
        let c = setup();
        for (id, k, m, v) in [
            (1, "AudioRouteSegmentEnd", "route", "person@invalid.test"),
            (2, "ConnectionInfo", "connection", "wifi"),
            (3, SETTINGS, "wifi_mode", "automatic"),
        ] {
            e(&c, id, 0, k, m, None, Some(v));
        }
        c.execute(
            "INSERT INTO history VALUES(0,'private-workstation-name')",
            [],
        )
        .unwrap();
        for s in ["routes", "network", "devices", "metrics", "series"] {
            let out = query(&c, &json!({"section":s})).unwrap().to_string();
            assert!(!out.contains("person@") && !out.contains("private-workstation"));
        }
        let r = query(&c, &json!({"section":"routes"})).unwrap();
        assert_eq!(r["total"], 1);
        assert_eq!(r["rows"][0]["eligible"], 1);
    }
    #[test]
    fn empty_and_bounded_large_event_series() {
        let c = setup();
        let v = query(&c, &json!({"section":"metrics"})).unwrap();
        assert_eq!(v["total"], 0);
        c.execute_batch("WITH RECURSIVE k(i) AS(SELECT 1 UNION ALL SELECT i+1 FROM k WHERE i<10000) INSERT INTO tech(event_id,ts,kind,metric,value) SELECT i,i*86400,'AudioFileSelection','bitrate_bps',160000 FROM k").unwrap();
        let months = query(&c, &json!({"section":"series","limit":100000})).unwrap();
        assert_eq!(months["rows"].as_array().unwrap().len(), 200);
        assert!(months["total"].as_u64().unwrap() > 200);
        let end = query(&c, &json!({"section":"series","offset":999999})).unwrap();
        assert!(end["rows"].as_array().unwrap().is_empty());
    }

    fn ts(day: &str) -> i64 {
        NaiveDate::parse_from_str(day, "%Y-%m-%d")
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
            .timestamp()
            - 32400
    }
    fn get_chart<'a>(v: &'a Value, id: &str) -> &'a Value {
        v["charts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id)
            .unwrap()
    }
    fn points<'a>(chart: &'a Value, i: usize) -> &'a Vec<Value> {
        chart["series"][i]["points"].as_array().unwrap()
    }
    #[test]
    fn leap_day_gaps_and_independent_series_denominators() {
        let c = setup();
        let feb28 = ts("2024-02-28");
        let mar1 = ts("2024-03-01");
        e(&c, 1, feb28, FILE, "bitrate_bps", Some(160000.), None);
        e(
            &c,
            1,
            feb28,
            FILE,
            "target_bitrate_bps",
            Some(320000.),
            None,
        );
        e(&c, 2, feb28, FILE, "event", Some(1.), None);
        e(&c, 3, mar1, FILE, "target_bitrate_bps", Some(96000.), None);
        let v=query(&c,&json!({"section":"series","grain":"day","metric":"bitrate_bps","offset":999,"q":"no matching row"})).unwrap();
        assert_eq!(v["total"], 0);
        let chart = get_chart(&v, "file");
        let a = points(chart, 0);
        let b = points(chart, 1);
        assert_eq!(a.len(), 3);
        assert_eq!(a[0]["value"], 160.);
        assert_eq!(a[0]["eligible"], 2);
        assert_eq!(a[0]["observed"], 1);
        assert_eq!(a[1]["label"], "2024-02-29");
        assert!(a[1]["value"].is_null());
        assert_eq!(a[1]["eligible"], 0);
        assert!(a[2]["value"].is_null());
        assert_eq!(a[2]["missing"], 1);
        assert_eq!(b[2]["value"], 96.);
        assert_eq!(chart["unit"], "kbps");
        assert_eq!(chart["range"]["totalPeriods"], 3);
        let table = query(
            &c,
            &json!({"section":"series","grain":"day","metric":"bitrate_bps"}),
        )
        .unwrap();
        assert_eq!(table["rows"][0]["period"], a[0]["label"]);
        assert_eq!(table["rows"][0]["mean"], a[0]["value"]);
    }
    #[test]
    fn jst_week_monday_and_day_filter_clip_partial_week() {
        let c = setup();
        let monday = ts("2024-03-04");
        e(&c, 1, monday - 1, FILE, "bitrate_bps", Some(96000.), None);
        e(&c, 2, monday, FILE, "bitrate_bps", Some(160000.), None);
        e(
            &c,
            3,
            monday + 86400,
            FILE,
            "bitrate_bps",
            Some(320000.),
            None,
        );
        let v = query(
            &c,
            &json!({"section":"series","grain":"week","metric":"bitrate_bps"}),
        )
        .unwrap();
        let points0 = points(get_chart(&v, "file"), 0);
        assert_eq!(points0[0]["label"], "2024-02-26");
        assert_eq!(points0[1]["label"], "2024-03-04");
        assert_eq!(points0[1]["value"], 240.);
        let only=query(&c,&json!({"section":"series","grain":"week","metric":"bitrate_bps","from":"2024-03-05","to":"2024-03-05"})).unwrap();
        let p = points(get_chart(&only, "file"), 0);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0]["label"], "2024-03-04");
        assert_eq!(p[0]["value"], 320.);
        assert_eq!(p[0]["eligible"], 1);
        assert!(query(&c, &json!({"section":"series","grain":"hours"})).is_err());
        assert!(query(&c, &json!({"section":"series","metric":"private-name"})).is_err());
        assert!(query(&c, &json!({"grain":false})).is_err());
    }
    #[test]
    fn chart_periods_are_capped_at_latest_200_not_the_table_page() {
        let c = setup();
        let start = ts("2024-01-01");
        for i in 0..260_i64 {
            e(
                &c,
                i,
                start + i * 86400,
                FILE,
                "bitrate_bps",
                Some(160000.),
                None,
            );
        }
        let v = query(
            &c,
            &json!({"section":"series","grain":"day","metric":"bitrate_bps","limit":1,"offset":10}),
        )
        .unwrap();
        let chart = get_chart(&v, "file");
        let p = points(chart, 0);
        assert_eq!(v["total"], 260);
        assert_eq!(v["rows"].as_array().unwrap().len(), 1);
        assert_eq!(p.len(), 200);
        assert_eq!(chart["truncated"], true);
        assert_eq!(chart["range"]["totalPeriods"], 260);
        assert_eq!(p[0]["label"], "2024-03-01");
        assert_eq!(chart["range"]["from"], p[0]["label"]);
        assert_eq!(chart["range"]["to"], p[199]["label"]);
    }
    #[test]
    fn network_units_modes_and_real_zero_are_not_combined_with_missing() {
        let c = setup();
        e(&c, 1, 0, DOWNLOAD, "cdn_bytes", Some(2. * 1048576.), None);
        e(&c, 2, 0, DOWNLOAD, "cdn_bytes", Some(0.), None);
        e(&c, 2, 0, DOWNLOAD, "cache_bytes", Some(0.), None);
        e(&c, 3, 0, SETTINGS, "wifi_mode", None, Some("automatic"));
        e(&c, 3, 0, SETTINGS, "wifi_bps", Some(160000.), None);
        let v = query(&c, &json!({"section":"network"})).unwrap();
        let c1 = get_chart(&v, "download");
        let p = points(c1, 0);
        assert_eq!(c1["unit"], "MiB");
        assert_eq!(p[0]["value"], 2.);
        assert_eq!(p[0]["observed"], 2);
        assert_eq!(p[1]["value"], 0.);
        assert_eq!(p[1]["missing"], 1);
        assert!(p[2]["value"].is_null());
        assert_eq!(p[2]["eligible"], 2);
        assert_eq!(p[2]["observed"], 0);
        let setting = points(get_chart(&v, "settings"), 0);
        assert_eq!(setting[0]["value"], 160.);
        assert!(setting[1]["value"].is_null());
        let mode = points(get_chart(&v, "wifi-mode"), 0);
        assert_eq!(mode[0]["label"], "自動");
        assert_eq!(row(&v, "cdn_bytes")["sum"], 2097152.);
    }
    #[test]
    fn quality_reports_no_false_zero_or_cause_and_preserves_fatal_denominator() {
        let c = setup();
        let start = ts("2025-01-01");
        e(
            &c,
            1,
            start,
            "PlaybackError",
            "playback_error",
            Some(1.),
            None,
        );
        e(&c, 1, start, "PlaybackError", "fatal", Some(0.), None);
        e(
            &c,
            2,
            start,
            "PlaybackError",
            "playback_error",
            Some(1.),
            None,
        );
        e(
            &c,
            3,
            start + 2 * 86400,
            "Stutter",
            "stutter",
            Some(1.),
            None,
        );
        e(&c, 4, start, "AudioResolve", "resolve_ms", Some(0.), None);
        e(
            &c,
            5,
            start,
            "AudioResolve",
            "resolve_ms",
            Some(604800000.),
            None,
        );
        let v = query(&c, &json!({"section":"quality","grain":"day"})).unwrap();
        let inc = get_chart(&v, "incidents");
        let fatal = points(inc, 3);
        let playback = points(inc, 1);
        assert_eq!(fatal[0]["value"], 0.);
        assert_eq!(fatal[0]["observed"], 1);
        assert_eq!(fatal[0]["eligible"], 2);
        assert_eq!(playback[0]["value"], 2.);
        assert!(playback[1]["value"].is_null());
        assert!(playback[2]["value"].is_null());
        assert_eq!(row(&v, "fatal")["sum"], fatal[0]["value"]);
        let l = get_chart(&v, "latency");
        let p = points(l, 0);
        assert_eq!(p[0]["value"], 302400000.);
        assert_eq!(p[0]["min"], 0.);
        assert!(points(l, 1)[0]["value"].is_null());
        assert_eq!(l["unit"], "ms");
    }
    #[test]
    fn chart_categories_are_private_safe_and_family_denominator_independent() {
        let c = setup();
        e(
            &c,
            1,
            0,
            "AudioRouteSegmentEnd",
            "route",
            None,
            Some("private headphones owner"),
        );
        e(&c, 2, 0, "AudioRouteSegmentEnd", "event", Some(1.), None);
        e(&c, 3, 0, "ConnectionInfo", "connection", None, Some("wifi"));
        e(
            &c,
            4,
            0,
            "ConnectionInfo",
            "connection",
            None,
            Some("ethernet"),
        );
        e(
            &c,
            5,
            0,
            "ConnectTransferResult",
            "result",
            None,
            Some("success"),
        );
        c.execute(
            "INSERT INTO history VALUES(0,'device-secret'),(0,NULL),(0,'windows')",
            [],
        )
        .unwrap();
        let routes = query(&c, &json!({"section":"routes"})).unwrap();
        let rp = points(get_chart(&routes, "routes"), 0);
        assert_eq!(rp.len(), 2);
        assert!(rp
            .iter()
            .all(|p| p["eligible"] == 2 && p["observed"] == 1 && p["missing"] == 1));
        let devices = query(&c, &json!({"section":"devices"})).unwrap();
        for (chart, n) in [("platform", 3), ("connection", 2), ("transfer", 1)] {
            assert!(points(get_chart(&devices, chart), 0)
                .iter()
                .all(|p| p["eligible"] == n));
        }
        assert!(
            !routes.to_string().contains("private headphones owner")
                && !devices.to_string().contains("device-secret")
        );
        let c = setup();
        assert!(query(&c, &json!({"section":"routes"})).unwrap()["charts"]
            .as_array()
            .unwrap()
            .is_empty());
    }

    fn dist_series<'a>(v: &'a Value, id: &str) -> &'a Value {
        v["series"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["key"] == id)
            .unwrap()
    }
    #[test]
    fn composition_exact_denominator_gaps_duplicates_pairing_and_privacy() {
        let c = setup();
        let day = ts("2024-02-28");
        // 3 source events on same day, one with missing selection. Two identical rows count once.
        e(&c, 1, day, FILE, "bitrate_bps", Some(160000.), None);
        e(&c, 1, day, FILE, "bitrate_bps", Some(160000.), None);
        e(&c, 1, day, FILE, "target_bitrate_bps", Some(320000.), None);
        e(&c, 2, day, FILE, "bitrate_bps", Some(320000.), None);
        e(&c, 2, day, FILE, "target_bitrate_bps", Some(320000.), None);
        e(&c, 3, day, FILE, "target_bitrate_bps", Some(96000.), None);
        // Separate source event with same timestamp never supplies OS.
        e(
            &c,
            4,
            day,
            "ConnectionInfo",
            "platform",
            None,
            Some("windows"),
        );
        e(
            &c,
            5,
            day + 2 * 86400,
            FILE,
            "bitrate_bps",
            Some(96000.),
            None,
        );
        e(
            &c,
            5,
            day + 2 * 86400,
            FILE,
            "target_bitrate_bps",
            Some(160000.),
            None,
        );
        let v=query(&c,&json!({"section":"series","metric":"bitrate_bps","grain":"day","offset":500,"limit":1})).unwrap();
        let d = get_chart(&v, "file-composition");
        assert_eq!(d["kind"], "stacked100");
        for s in d["series"].as_array().unwrap() {
            assert_eq!(s["points"][0]["eligible"], 3);
            assert_eq!(s["points"][0]["observed"], 2);
            assert_eq!(s["points"][0]["missing"], 1);
            assert!(s["points"][1]["value"].is_null() && s["points"][1]["count"].is_null());
        }
        let p = dist_series(d, "bps-160000");
        assert_eq!(p["points"][0]["count"], 1);
        let p = dist_series(d, "missing");
        assert_eq!(p["points"][0]["count"], 1);
        let sum: f64 = d["series"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["points"][0]["value"].as_f64().unwrap())
            .sum();
        assert!((sum - 100.).abs() < 1e-9);
        let cmp = get_chart(&v, "file-rate-compare");
        assert_eq!(cmp["comparison"]["eligible"], 4);
        assert_eq!(cmp["comparison"]["paired"], 3);
        assert_eq!(cmp["comparison"]["lower"], 2);
        assert_eq!(cmp["comparison"]["equal"], 1);
        assert_eq!(cmp["comparison"]["missing"], 1);
        assert!(!v["charts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["id"] == "file-platform-composition"));
        assert_eq!(d["summary"]["eligible"], 4);
    }
    #[test]
    fn top_six_other_and_platform_same_event_are_exact() {
        let c = setup();
        let day = ts("2025-01-01");
        for i in 1..=8 {
            e(
                &c,
                i,
                day,
                FILE,
                "bitrate_bps",
                Some(i as f64 * 1000.),
                None,
            );
            e(
                &c,
                i,
                day,
                FILE,
                "platform",
                None,
                Some(if i == 1 {
                    "secret-device-name"
                } else {
                    "android"
                }),
            );
        }
        e(&c, 9, day, FILE, "event", Some(1.), None);
        e(&c, 9, day, FILE, "platform", None, Some("ios"));
        let v = query(
            &c,
            &json!({"section":"series","grain":"week","metric":"bitrate_bps"}),
        )
        .unwrap();
        let d = get_chart(&v, "file-composition");
        assert_eq!(d["series"].as_array().unwrap().len(), 8);
        assert_eq!(dist_series(d, "other")["points"][0]["count"], 2);
        assert_eq!(dist_series(d, "missing")["points"][0]["count"], 1);
        assert_eq!(d["summary"]["eligible"], 9);
        assert_eq!(d["summary"]["observed"], 8);
        let os = get_chart(&v, "file-platform-composition");
        let p = dist_series(os, "missing")["points"].as_array().unwrap();
        assert!(p.iter().any(|x| x["label"] == "iOS"
            && x["value"] == 100.
            && x["missing"] == 1
            && x["eligible"] == 1));
        assert!(p
            .iter()
            .any(|x| x["label"] == "Android" && x["eligible"] == 7));
        assert!(!v.to_string().contains("secret-device-name"));
    }
    #[test]
    fn category_time_families_and_scope_new_values_versus_old_missing() {
        let c = setup();
        let day = ts("2025-02-02");
        e(
            &c,
            1,
            day,
            "AudioRouteSegmentEnd",
            "route",
            None,
            Some("bluetooth"),
        );
        e(
            &c,
            1,
            day,
            "AudioRouteSegmentEnd",
            "platform",
            None,
            Some("android"),
        );
        e(&c, 2, day, "AudioRouteSegmentEnd", "event", Some(1.), None);
        e(
            &c,
            3,
            day,
            "ConnectionInfo",
            "connection",
            None,
            Some("wifi"),
        );
        e(
            &c,
            4,
            day + 86400,
            "ConnectionInfo",
            "connection",
            None,
            Some("cellular"),
        );
        c.execute(
            "INSERT INTO history VALUES(?,'ios'),(?,'ios'),(?,NULL)",
            params![day, day, day + 86400],
        )
        .unwrap();
        let route = query(&c, &json!({"section":"routes","grain":"week"})).unwrap();
        let r = get_chart(&route, "route-composition");
        assert_eq!(dist_series(r, "bluetooth")["points"][0]["value"], 50.);
        assert_eq!(dist_series(r, "missing")["points"][0]["value"], 50.);
        let os = get_chart(&route, "route-platform-composition");
        assert_eq!(os["summary"]["eligible"], 2);
        let dev = query(&c, &json!({"section":"devices","grain":"day"})).unwrap();
        assert_eq!(
            get_chart(&dev, "platform-composition")["summary"]["eligible"],
            3
        );
        assert_eq!(
            get_chart(&dev, "connection-composition")["summary"]["eligible"],
            2
        );
        assert!(!dev["charts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["id"] == "connection-platform-composition"));
        e(&c, 5, day, DOWNLOAD, "event", Some(1.), None);
        let old = query(&c, &json!({"section":"network"})).unwrap();
        assert!(row(&old, "wifi_bytes")["sum"].is_null());
        assert!(!old["charts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["id"] == "download-network"));
        e(&c, 6, day, DOWNLOAD, "wifi_bytes", Some(1048576.), None);
        e(&c, 6, day, DOWNLOAD, "carrier_bytes", Some(0.), None);
        e(&c, 6, day, DOWNLOAD, "download_ms", Some(12.), None);
        let fresh = query(&c, &json!({"section":"network"})).unwrap();
        let bytes = get_chart(&fresh, "download-network");
        let p = points(bytes, 0);
        assert_eq!(p[0]["value"], 1.);
        assert_eq!(p[0]["eligible"], 2);
        assert_eq!(p[0]["observed"], 1);
        assert_eq!(p[1]["value"], 0.);
        assert!(p[2]["value"].is_null());
        let quality = query(&c, &json!({"section":"quality"})).unwrap();
        assert_eq!(
            points(get_chart(&quality, "download-latency"), 0)[0]["value"],
            12.
        );
    }
    #[test]
    fn composition_cap_keeps_exact_totals_and_recent_calendar_bins() {
        let c = setup();
        let day = ts("2020-01-01");
        c.execute_batch("WITH RECURSIVE k(i) AS(SELECT 1 UNION ALL SELECT i+1 FROM k WHERE i<10000) INSERT INTO tech(event_id,ts,kind,metric,value) SELECT i,1577804400+i*86400,'AudioFileSelection','bitrate_bps',160000 FROM k").unwrap();
        for i in 0..10 {
            e(&c, 20000 + i, day, FILE, "bitrate_bps", Some(320000.), None);
        }
        let v=query(&c,&json!({"section":"series","grain":"day","metric":"bitrate_bps","offset":10000,"limit":1})).unwrap();
        let d = get_chart(&v, "file-composition");
        assert_eq!(d["summary"]["eligible"], 10010);
        assert_eq!(d["range"]["shownPeriods"], 200);
        assert_eq!(d["truncated"], true);
        assert_eq!(
            dist_series(d, "bps-160000")["points"]
                .as_array()
                .unwrap()
                .len(),
            200
        );
        assert_eq!(dist_series(d, "bps-160000")["points"][199]["value"], 100.);
    }

    #[test]
    fn localized_technical_charts_have_keys_and_params_without_changing_observations() {
        let c = setup();
        let day = ts("2025-01-01");
        e(&c, 1, day, FILE, "bitrate_bps", Some(160000.), None);
        e(&c, 1, day, FILE, "platform", None, Some("android"));
        e(&c, 2, day + 86400, FILE, "event", Some(1.), None);
        e(&c, 3, day, DOWNLOAD, "wifi_bytes", Some(0.), None);
        e(
            &c,
            4,
            day,
            "AudioRouteSegmentEnd",
            "route",
            None,
            Some("speaker"),
        );
        e(
            &c,
            5,
            day,
            "ConnectionInfo",
            "connection",
            None,
            Some("wifi"),
        );
        e(&c, 6, day, SETTINGS, "wifi_mode", None, Some("automatic"));
        e(&c, 7, day, "PlaybackError", "fatal", Some(0.), None);
        c.execute("INSERT INTO history VALUES(?,'ios')", [day])
            .unwrap();
        fn assert_parts(v: &Value) {
            match v {
                Value::Array(a) => {
                    for x in a {
                        assert_parts(x)
                    }
                }
                Value::Object(m) => {
                    for (k, x) in m {
                        if k.ends_with("Parts") {
                            for part in x.as_array().unwrap() {
                                assert!(
                                    part["key"].as_str().is_some_and(|s| !s.is_empty()),
                                    "unmapped presentation part: {part}"
                                )
                            }
                        }
                        assert_parts(x)
                    }
                }
                _ => {}
            }
        }
        for section in [
            "metrics", "series", "network", "routes", "devices", "quality",
        ] {
            let v = query(
                &c,
                &json!({"section":section,"grain":"day","metric":"bitrate_bps"}),
            )
            .unwrap();
            assert_parts(&v);
            assert_eq!(v["noteParts"].as_array().unwrap().len(), 2);
            for chart in v["charts"].as_array().unwrap() {
                assert!(chart["titleKey"]
                    .as_str()
                    .is_some_and(|s| s.starts_with("data.tech.")));
                assert!(chart.get("noteKey").is_some() || chart.get("noteParts").is_some());
            }
        }
        let v = query(
            &c,
            &json!({"section":"series","grain":"day","metric":"bitrate_bps"}),
        )
        .unwrap();
        let chart = get_chart(&v, "file-composition");
        assert_eq!(chart["titleKey"], "data.tech.bitrateTrend");
        let p = dist_series(chart, "missing");
        assert_eq!(p["labelKey"], "data.tech.missing");
        assert_eq!(p["points"][1]["count"], 1);
        assert_eq!(p["points"][1]["value"], 100.);
        assert_eq!(chart["noteParts"][2]["params"]["from"], "2025-01-01");
        assert!(p["points"][0].get("labelKey").is_none());
    }
}
