//! Offline, evidence-bounded telemetry. An event is never joined to another by timestamp.
use chrono::NaiveDate;
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::collections::BTreeMap;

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
    json!({"view":"technical","section":section,"columns":columns(cols),"total":total,"offset":offset,"limit":limit,"rows":rows.into_iter().skip(offset).take(limit).collect::<Vec<_>>(),"summary":summary,"note":note})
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
    s("ap_bytes", "AP 取得量", DOWNLOAD, "B", 1., "bytes", true),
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
    count: u64,
    sources: BTreeMap<String, u64>,
    stats: BTreeMap<&'static str, Stat>,
    // Months contain only aggregated observations. Unknown dates are a separate bucket.
    monthly: BTreeMap<(String, &'static str), (u64, Stat)>,
    classes: BTreeMap<(&'static str, &'static str), u64>,
}
struct Event {
    month: String,
    kind: String,
    id: i64,
    nums: BTreeMap<String, f64>,
    cats: BTreeMap<String, String>,
}
impl Data {
    fn consume(&mut self, e: Event, series: bool) {
        self.count += 1;
        *self.sources.entry(e.kind.clone()).or_default() += 1;
        for sp in SPECS.iter().filter(|sp| sp.kind == e.kind) {
            let n = e
                .nums
                .get(sp.key)
                .copied()
                .filter(|n| {
                    n.is_finite()
                        && (*n > 0. || (sp.allow_zero && *n == 0.))
                        && (sp.group != "flag" || *n == 0. || *n == 1.)
                        && (sp.group != "event" || *n == 1.)
                })
                .map(|n| n / sp.divisor);
            if let Some(n) = n {
                self.stats.entry(sp.key).or_default().add(n);
            }
            if series && matches!(sp.group, "network" | "bitrate") {
                let (base, st) = self.monthly.entry((e.month.clone(), sp.key)).or_default();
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
fn read(c: &Connection, lo: Option<i64>, hi: Option<i64>, series: bool) -> Result<Data, String> {
    // Fold by original event key; two events with equal timestamps remain independent.
    // Conflicting repeat values on a single event are missing rather than double-weighted.
    const SQL:&str="SELECT event_id,kind,COALESCE(strftime('%Y-%m',min(ts),'unixepoch','+9 hours'),'日付不明'),metric,
        CASE WHEN COUNT(DISTINCT value)=1 THEN MIN(value) END,
        CASE WHEN COUNT(DISTINCT category)=1 THEN MIN(category) END
        FROM tech WHERE (?1 IS NULL OR ts>=?1) AND (?2 IS NULL OR ts<?2)
        AND kind IN ('AudioFileSelection','AudioStreamingSettingsReport','Download','AudioRouteSegmentEnd','ConnectionInfo','ConnectTransferResult','AudioResolve','Stutter','PlaybackError','PlaybackRetry')
        GROUP BY event_id,kind,metric ORDER BY event_id,kind";
    let mut stmt = c.prepare(SQL).map_err(failure)?;
    let mut rows = stmt.query(params![lo, hi]).map_err(failure)?;
    let mut d = Data::default();
    let mut last: Option<Event> = None;
    while let Some(row) = rows.next().map_err(failure)? {
        let id: i64 = row.get(0).map_err(failure)?;
        let kind: String = row.get(1).map_err(failure)?;
        if !last.as_ref().is_some_and(|e| e.id == id && e.kind == kind) {
            if let Some(e) = last.take() {
                d.consume(e, series)
            }
            last = Some(Event {
                id,
                kind,
                month: row.get(2).map_err(failure)?,
                nums: BTreeMap::new(),
                cats: BTreeMap::new(),
            })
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
        d.consume(e, series)
    }
    Ok(d)
}
fn statrow(sp: &Spec, st: Stat, base: u64) -> Value {
    let additive = matches!(sp.group, "bytes" | "flag" | "event");
    json!({"metric":sp.label,"metric_key":sp.key,"source":sp.kind,"unit":sp.unit,
        "mean":if matches!(sp.group,"flag"|"event"){None}else{st.mean()},"min":if !additive{st.low}else{None},"max":if !additive{st.high}else{None},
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
                    json!({"metric":label,"source":kind,"category":category,"unit":"件","sum":n,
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
pub fn query(c: &Connection, o: &Value) -> Answer {
    let section = o["section"].as_str().unwrap_or("metrics");
    if !matches!(
        section,
        "metrics" | "series" | "network" | "routes" | "devices"
    ) {
        return Err("技術分析の表示区分が正しくありません。".into());
    }
    let (lo, hi) = bounds(o)?;
    let d = read(c, lo, hi, section == "series")?;
    let summary = json!([{"label":"期間内の技術イベント","value":d.count,"unit":"件"},{"label":"ファイル選択","value":d.sources.get(FILE).unwrap_or(&0),"unit":"件"},{"label":"回線設定レポート","value":d.sources.get(SETTINGS).unwrap_or(&0),"unit":"件"}]);
    let mut cols = NUMCOLS.to_vec();
    let mut rows = Vec::new();
    let note = match section {
        "series" => {
            cols.insert(0, ("month", "記録月（JST）"));
            for ((month, key), (n, stat)) in &d.monthly {
                if o["metric"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty() && s != *key)
                {
                    continue;
                }
                let Some(sp) = SPECS.iter().find(|sp| sp.key == *key) else {
                    continue;
                };
                let mut r = statrow(sp, *stat, *n);
                r["month"] = json!(month);
                rows.push(r);
            }
            "JSTの記録月別。平均は各イベントを同じ重みで計算。未記録の月は補間せず、欠測は0にしません。設定・ファイル情報であり、聴こえた音質や実測転送速度ではありません。"
        }
        "network" => {
            cols.insert(1, ("category", "分類"));
            for sp in SPECS
                .iter()
                .filter(|sp| matches!(sp.group, "network" | "bytes"))
            {
                let st = d.stats.get(sp.key).copied().unwrap_or_default();
                let n = d.sources.get(sp.kind).copied().unwrap_or(0);
                if n > 0 {
                    rows.push(statrow(sp, st, n));
                }
            }
            rows.extend(classes(&d, section));
            "Wi-Fi・モバイルは別々の設定項目です。取得量はDownloadイベントの経路別バイト数で、どの回線で取得したかは推定しません。実測0 Bは有効。自動・未設定を0 kbpsとして平均しません。"
        }
        "routes" => {
            cols = CATCOLS.to_vec();
            rows = classes(&d, section);
            "出力区間終了で報告された経路分類の件数です。接続時間・機器名・実際に届いた先は分かりません。「未記録」は分類情報がなかった件数です。"
        }
        "devices" => {
            cols = CATCOLS.to_vec();
            rows = classes(&d, section);
            let mut stmt=c.prepare("SELECT platform,count(*) FROM history WHERE (?1 IS NULL OR ts>=?1) AND (?2 IS NULL OR ts<?2) GROUP BY platform").map_err(failure)?;
            let hosts = stmt
                .query_map(params![lo, hi], |r| {
                    Ok((r.get::<_, Option<String>>(0)?, r.get::<_, u64>(1)?))
                })
                .map_err(failure)?;
            let mut counts: BTreeMap<&str, u64> = BTreeMap::new();
            let mut n = 0;
            for row in hosts {
                let (p, count) = row.map_err(failure)?;
                n += count;
                *counts.entry(cat("platform", p.as_deref())).or_default() += count;
            }
            let missing = counts.get("未記録").copied().unwrap_or(0);
            for (k, num) in counts {
                rows.push(json!({"metric":"履歴の端末種別","category":k,"sum":num,"observed":n-missing,"eligible":n,"missing":missing,"source":"主履歴"}));
            }
            "端末種別は主履歴件数、接続方式・転送結果はそれぞれ別の技術イベント件数。台数ではなく、同時刻だけで記録同士を結合しません。端末固有名・IP・位置は表示しません。"
        }
        _ => {
            for sp in SPECS {
                let n = d.sources.get(sp.kind).copied().unwrap_or(0);
                if n > 0 {
                    rows.push(statrow(
                        sp,
                        d.stats.get(sp.key).copied().unwrap_or_default(),
                        n,
                    ));
                }
            }
            "各行の対象はその種類の技術イベント、観測数は有効値のあるイベントです。kbpsは1,000 bps。選択ファイル・目標・有効な希望設定・選択設定は別物で、再生中の実測速度や可聴音質ではありません。取得量・遅延・エラーを因果関係として扱いません。"
        }
    };
    Ok(page(o, &cols, rows, summary, note, section))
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
}
