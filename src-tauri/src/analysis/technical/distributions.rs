//! Exact composition by event family. No raw device names, identifiers, or URIs.
use super::localized;
use super::{cat, DateRange, Event, Grain, CHART_LIMIT, FILE, SETTINGS};
use chrono::NaiveDate;
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const MISSING: &str = "missing";
const OTHER: &str = "other";
const MAX_RATES: usize = 6;
type Buckets = BTreeMap<String, u64>;

/// Choose actual recorded rates, not pre-assigned quality names (which imply an audible tier).
/// Rank by combined selected/file-target counts across the filtered period. Conflicting duplicate
/// values from one source event are missing. Grouping is performed by SQLite, not loaded raw data.
pub(super) fn top_rates(c: &Connection, lo: i64, hi: i64) -> rusqlite::Result<BTreeSet<i64>> {
    let mut s=c.prepare("WITH observations AS (
        SELECT event_id,metric,CASE WHEN COUNT(DISTINCT value)=1 THEN MIN(value) END v
        FROM tech WHERE ts>=?1 AND ts<?2 AND kind='AudioFileSelection'
        AND metric IN ('bitrate_bps','target_bitrate_bps') GROUP BY event_id,metric
      ) SELECT CAST(v AS INTEGER) FROM observations WHERE v>=1 AND v<=100000000 AND v=CAST(v AS INTEGER)
      GROUP BY v ORDER BY COUNT(*) DESC,v DESC LIMIT ?3")?;
    let rates = s.query_map(params![lo, hi, MAX_RATES], |r| r.get(0))?;
    rates.collect::<rusqlite::Result<BTreeSet<_>>>()
}

fn class(metric: &str, value: Option<&str>) -> &'static str {
    let Some(v) = value else { return MISSING };
    match (metric, v) {
        ("route", "speaker") => "speaker",
        ("route", "headphones") => "headphones",
        ("route", "bluetooth") => "bluetooth",
        ("route", "airplay") => "airplay",
        ("route", "usb") => "usb",
        ("route", "hdmi") => "hdmi",
        ("route", "car") => "car",
        ("connection", "wifi") => "wifi",
        ("connection", "cellular") => "cellular",
        ("connection", "ethernet") => "ethernet",
        ("result", "success") => "success",
        ("result", "failure") => "failure",
        ("wifi_mode" | "cellular_mode", "automatic") => "automatic",
        ("wifi_mode" | "cellular_mode", "fixed") => "fixed",
        ("wifi_mode" | "cellular_mode", "unset") => "unset",
        ("platform", "windows") => "windows",
        ("platform", "macos") => "macos",
        ("platform", "linux") => "linux",
        ("platform", "android") => "android",
        ("platform", "ios") => "ios",
        ("platform", "web") => "web",
        _ => OTHER,
    }
}
fn valid_rate(event: &Event, metric: &str) -> Option<i64> {
    event
        .nums
        .get(metric)
        .copied()
        .filter(|n| n.is_finite() && *n >= 1. && *n <= 100_000_000. && n.fract() == 0.)
        .map(|n| n as i64)
}
fn rate_key(event: &Event, metric: &str, top: &BTreeSet<i64>) -> String {
    let Some(bps) = valid_rate(event, metric) else {
        return MISSING.into();
    };
    if top.contains(&bps) {
        format!("bps-{bps}")
    } else {
        OTHER.into()
    }
}
fn label(metric: &str, key: &str) -> String {
    if key == MISSING {
        return "未記録".into();
    }
    if key == OTHER {
        return "その他".into();
    }
    if let Some(rate) = key.strip_prefix("bps-").and_then(|s| s.parse::<i64>().ok()) {
        let v = rate as f64 / 1000.;
        return format!("{v} kbps");
    }
    cat(metric, Some(key)).into()
}
fn source(metric: &str) -> &'static str {
    match metric {
        "bitrate_bps" | "target_bitrate_bps" => FILE,
        "wifi_mode" | "cellular_mode" => SETTINGS,
        "route" => "AudioRouteSegmentEnd",
        "connection" => "ConnectionInfo",
        "result" => "ConnectTransferResult",
        "platform" => "主履歴",
        _ => "対象イベント",
    }
}
fn dist_count(b: &Buckets) -> u64 {
    b.values().sum()
}
fn missing_count(b: &Buckets) -> u64 {
    b.get(MISSING).copied().unwrap_or(0)
}
fn add_count(b: &mut Buckets, key: &str, n: u64) {
    *b.entry(key.to_owned()).or_default() += n;
}
fn point(x: &str, key: &str, b: &Buckets, metric: &str) -> Value {
    let total = dist_count(b);
    let missing = missing_count(b);
    let n = b.get(key).copied().unwrap_or(0);
    json!({"label":x,"value":(total>0).then(||100.*n as f64/total as f64),
      "count":(total>0).then_some(n),"observed":total-missing,"eligible":total,"missing":missing,
      "source":source(metric)})
}
fn summary(b: &Buckets, metric: &str) -> Value {
    let total = dist_count(b);
    let missing = missing_count(b);
    // Exclude missing from the top-two known categories, but retain it in denominators.
    let mut top = b
        .iter()
        .filter(|(k, n)| k.as_str() != MISSING && **n > 0)
        .collect::<Vec<_>>();
    top.sort_by(|(ka, na), (kb, nb)| nb.cmp(na).then_with(|| ka.cmp(kb)));
    json!({"eligible":total,"observed":total-missing,"missing":missing,
      "top":top.into_iter().take(2).map(|(k,n)|json!({"key":k,"label":label(metric,k),"count":n,"value":100.*(*n as f64)/total as f64})).collect::<Vec<_>>()})
}
fn order_key(k: &str) -> (u8, i64, &str) {
    if k == MISSING {
        (3, 0, k)
    } else if k == OTHER {
        (2, 0, k)
    } else if let Some(b) = k.strip_prefix("bps-").and_then(|s| s.parse::<i64>().ok()) {
        (0, b, k)
    } else {
        (1, 0, k)
    }
}
fn ordered<'a>(keys: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut set: BTreeSet<String> = keys.cloned().collect();
    set.insert(MISSING.into());
    let mut out = set.into_iter().collect::<Vec<_>>();
    out.sort_by(|a, b| order_key(a).cmp(&order_key(b)));
    out
}
#[derive(Default)]
pub(super) struct Dist {
    whole: Buckets,
    // Retain at most CHART_LIMIT distinct dates. Display ticks include calendar gaps,
    // so every tick in the final CHART_LIMIT necessarily remains here.
    periods: BTreeMap<NaiveDate, Buckets>,
    by_platform: BTreeMap<String, Buckets>,
    dates: DateRange,
}
impl Dist {
    fn add(
        &mut self,
        key: &str,
        date: Option<NaiveDate>,
        grain: Grain,
        platform: Option<&str>,
        n: u64,
    ) {
        add_count(&mut self.whole, key, n);
        self.dates.add(date);
        if let Some(d) = date.and_then(|d| grain.bucket(d)) {
            add_count(self.periods.entry(d).or_default(), key, n);
            while self.periods.len() > CHART_LIMIT {
                self.periods.pop_first();
            }
        }
        if let Some(p) = platform {
            add_count(self.by_platform.entry(p.to_owned()).or_default(), key, n)
        }
    }
    pub(super) fn time(
        &self,
        metric: &str,
        id: &str,
        title: &str,
        grain: Grain,
        note: &str,
    ) -> Option<Value> {
        let first = grain.bucket(self.dates.first?)?;
        let last = grain.bucket(self.dates.last?)?;
        let count = grain.distance(first, last);
        let mut ticks = Vec::new();
        let mut at = last;
        for _ in 0..CHART_LIMIT {
            ticks.push(at);
            if at <= first {
                break;
            }
            let Some(prev) = grain.prev(at) else { break };
            at = prev
        }
        ticks.reverse();
        let keys = ordered(self.whole.keys());
        let empty = BTreeMap::new();
        let series=keys.iter().map(|k|json!({"key":k,"label":label(metric,k),
            "points":ticks.iter().map(|d|point(&grain.label_date(*d),k,self.periods.get(d).unwrap_or(&empty),metric)).collect::<Vec<_>>() })).collect::<Vec<_>>();
        let from = grain.label_date(*ticks.first()?);
        let to = grain.label_date(*ticks.last()?);
        let truncated = count > ticks.len() as u64;
        let notice = if truncated {
            format!(
                "直近{} / {count}期間（{from}〜{to}）。古い期間は日付で絞り込めます。",
                ticks.len()
            )
        } else {
            format!("{from}〜{to}。")
        };
        Some(
            json!({"id":id,"title":title,"kind":"stacked100","unit":"%","series":series,
          "range":{"from":from,"to":to,"totalPeriods":count,"shownPeriods":ticks.len()},
          "truncated":truncated,"observedRange":self.dates.json(),"summary":summary(&self.whole,metric),
          "note":format!("{note} 分母は各期間の対象イベント全件。未記録も分母に残し、対象イベント0の期間は空欄。{notice} 指定期間内のみを集計し、両端の週・月は途中の場合があります。要約は日付指定全体です。"),
          "noteParts":[localized::part(note),localized::part("分母は各期間の対象イベント全件。未記録も分母に残し、対象イベント0の期間は空欄。"),localized::dynamic(if truncated {"data.tech.distTrunc"}else{"data.tech.distRange"},json!({"from":from,"to":to,"total":count,"shown":ticks.len()}),&notice),localized::part("指定期間内のみを集計し、両端の週・月は途中の場合があります。要約は日付指定全体です。")],"noteSeparator":" "}),
        )
    }
    pub(super) fn by_platform(
        &self,
        metric: &str,
        id: &str,
        title: &str,
        note: &str,
    ) -> Option<Value> {
        // Do not imply that a technical event had the platform of a nearby playback.
        if !self.by_platform.keys().any(|k| k != MISSING) {
            return None;
        }
        let keys = ordered(self.whole.keys());
        let groups = ordered(self.by_platform.keys())
            .into_iter()
            .filter(|k| self.by_platform.contains_key(k))
            .collect::<Vec<_>>();
        let series=keys.iter().map(|k|json!({"key":k,"label":label(metric,k),
            "points":groups.iter().map(|p|point(&label("platform",p),k,&self.by_platform[p],metric)).collect::<Vec<_>>() })).collect::<Vec<_>>();
        Some(
            json!({"id":id,"title":title,"kind":"stacked100","unit":"%","series":series,
          "truncated":false,"observedRange":self.dates.json(),"summary":summary(&self.whole,metric),
          "note":format!("{note} 同じ技術イベントに記録されたOS分類のみ使用。OS未記録は別の分母。各OSのイベント数で100%にし、同時刻の別イベント・端末固有名は使いません。"),
          "noteParts":[localized::part(note),localized::part("同じ技術イベントに記録されたOS分類のみ使用。OS未記録は別の分母。各OSのイベント数で100%にし、同時刻の別イベント・端末固有名は使いません。")],"noteSeparator":" "}),
        )
    }
}
#[derive(Default)]
pub(super) struct Distributions {
    values: BTreeMap<&'static str, Dist>,
    top: BTreeSet<i64>,
    pairing: Buckets,
}
impl Distributions {
    pub(super) fn with_rates(top: BTreeSet<i64>) -> Self {
        Self {
            top,
            ..Default::default()
        }
    }
    pub(super) fn get(&self, key: &str) -> Option<&Dist> {
        self.values.get(key)
    }
    pub(super) fn add_event(&mut self, e: &Event, grain: Grain) {
        let os = class("platform", e.cats.get("platform").map(String::as_str));
        if e.kind == FILE {
            let k = match (
                valid_rate(e, "bitrate_bps"),
                valid_rate(e, "target_bitrate_bps"),
            ) {
                (Some(a), Some(b)) if a == b => "equal",
                (Some(a), Some(b)) if a < b => "lower",
                (Some(_), Some(_)) => "higher",
                _ => MISSING,
            };
            add_count(&mut self.pairing, k, 1);
        }
        let metrics: &[&'static str] = match e.kind.as_str() {
            FILE => &["bitrate_bps", "target_bitrate_bps"],
            SETTINGS => &["wifi_mode", "cellular_mode"],
            "AudioRouteSegmentEnd" => &["route"],
            "ConnectionInfo" => &["connection"],
            "ConnectTransferResult" => &["result"],
            _ => &[],
        };
        for &metric in metrics {
            let key = if matches!(metric, "bitrate_bps" | "target_bitrate_bps") {
                rate_key(e, metric, &self.top)
            } else {
                class(metric, e.cats.get(metric).map(String::as_str)).into()
            };
            self.values
                .entry(metric)
                .or_default()
                .add(&key, e.date, grain, Some(os), 1);
        }
    }
    pub(super) fn compare_rates(&self) -> Option<Value> {
        let actual = self.get("bitrate_bps")?;
        let desired = self.get("target_bitrate_bps")?;
        let keys = ordered(actual.whole.keys().chain(desired.whole.keys()));
        let series=[("bitrate_bps","選択ファイル",actual),("target_bitrate_bps","希望・目標",desired)].into_iter().map(|(key,name,dist)|json!({
            "key":key,"label":name,"points":keys.iter().map(|k|point(&label(key,k),k,&dist.whole,key)).collect::<Vec<_>>()
        })).collect::<Vec<_>>();
        let paired = dist_count(&self.pairing) - missing_count(&self.pairing);
        let exact = |k: &str| self.pairing.get(k).copied().unwrap_or(0);
        Some(
            json!({"id":"file-rate-compare","title":"希望・目標と選択ファイルの構成比較","kind":"bar","unit":"%","series":series,"truncated":false,
          "observedRange":actual.dates.json(),"summary":summary(&actual.whole,"bitrate_bps"),
          "comparison":{"eligible":dist_count(&self.pairing),"paired":paired,"equal":exact("equal"),"lower":exact("lower"),"higher":exact("higher"),"missing":exact(MISSING)},
          "note":"各バーは指定期間の全AudioFileSelectionイベントに対する構成比。希望・目標と選択ファイルは共通の対象分母ですが、各値の有効観測数は別々です。上位6つの実記録ビットレートを両項目合算の記録頻度で選び、残りはその他。同一イベントの両値が有効な場合だけ一致・上下を比較します（選択ファイルの要約）。数値の比率であり可聴音質の評価ではありません。"}),
        )
    }
    // The history OS distribution has its own source and never participates in technical cross-tabs.
    pub(super) fn add_history_platform(
        &mut self,
        date: Option<NaiveDate>,
        grain: Grain,
        value: Option<&str>,
        n: u64,
    ) {
        self.values.entry("platform").or_default().add(
            class("platform", value),
            date,
            grain,
            None,
            n,
        )
    }
}
