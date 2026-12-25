//! Record-bounded discovery retention. All comparisons use exact track URIs,
//! positive recorded duration and the selected primary history. No online data.
use super::technical::{bounds, failure, pagination, search, Answer};
use chrono::DateTime;
use rusqlite::Connection;
#[cfg(test)]
use rusqlite::params;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
pub(super) const DAY: i64 = 86400;
pub(super) const DORMANT: i64 = 90 * DAY;
const MAX_IDENTITIES: usize = 200_000;
const MAX_PRIMARY_POSITIVE: u64 = 2_000_000;
const MAX_TEXT_BYTES: usize = 96 * 1024 * 1024;
const TOO_LARGE: &str = "data.retention.tooLarge";
pub(super) const VALID:&str="length(uri)=36 AND substr(uri,1,14)='spotify:track:' AND substr(uri,15) NOT GLOB '*[^a-zA-Z0-9]*'";
pub(super) fn valid_uri(u: &str) -> bool {
    u.len() == 36
        && u.starts_with("spotify:track:")
        && u.as_bytes()[14..].iter().all(u8::is_ascii_alphanumeric)
}
pub(super) fn day(ts: i64) -> Option<String> {
    Some(
        DateTime::from_timestamp(ts.checked_add(32400)?, 0)?
            .date_naive()
            .to_string(),
    )
}
fn label(v: Option<String>) -> Option<String> {
    v.map(|s| {
        s.chars()
            .filter(|c| !c.is_control())
            .take(240)
            .collect::<String>()
    })
    .filter(|s| !s.trim().is_empty())
}
pub(super) fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}
#[derive(Default, Clone)]
pub(super) struct Meta {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    rank: (u8, i64, u8),
}
impl Meta {
    fn new(t: Option<String>, a: Option<String>, l: Option<String>, ts: i64, priority: u8) -> Self {
        let (t, a, l) = (label(t), label(a), label(l));
        let quality = u8::from(t.is_some()) * 4 + u8::from(a.is_some()) * 2 + u8::from(l.is_some());
        Self {
            title: t,
            artist: a,
            album: l,
            rank: (quality, ts, priority),
        }
    }
    fn bytes(&self) -> usize {
        [&self.title, &self.artist, &self.album]
            .iter()
            .filter_map(|v| v.as_ref())
            .map(|v| v.len())
            .sum()
    }
    pub(super) fn named(&self) -> bool {
        self.title.is_some() && self.artist.is_some()
    }
    fn key(&self) -> Option<(String, String)> {
        Some((norm(self.title.as_deref()?), norm(self.artist.as_deref()?)))
    }
    fn consider(&mut self, new: Meta) {
        let order = (new.rank, &new.title, &new.artist, &new.album);
        let old = (self.rank, &self.title, &self.artist, &self.album);
        if order > old {
            *self = new
        }
    }
}
#[derive(Default, Clone, Copy)]
struct Evidence {
    first: Option<i64>,
    first_positive: Option<i64>,
    last_positive: Option<i64>,
}
fn min_opt(a: Option<i64>, b: i64) -> Option<i64> {
    Some(a.map_or(b, |v| v.min(b)))
}
fn max_opt(a: Option<i64>, b: i64) -> Option<i64> {
    Some(a.map_or(b, |v| v.max(b)))
}
impl Evidence {
    fn add(&mut self, ts: i64, positive: bool) {
        self.first = min_opt(self.first, ts);
        if positive {
            self.first_positive = min_opt(self.first_positive, ts);
            self.last_positive = max_opt(self.last_positive, ts);
        }
    }
    fn merge(&mut self, b: Self) {
        if let Some(v) = b.first {
            self.first = min_opt(self.first, v)
        }
        if let Some(v) = b.first_positive {
            self.first_positive = min_opt(self.first_positive, v)
        }
        if let Some(v) = b.last_positive {
            self.last_positive = max_opt(self.last_positive, v)
        }
    }
}
#[derive(Default)]
pub(super) struct Rec {
    pub first: i64,
    pub count: u64,
}
#[derive(Default)]
pub(super) struct Track {
    pub meta: Meta,
    evidence: Evidence,
    names: Evidence,
    pub positive: Vec<i64>,
    pub saved: bool,
    pub playlist: bool,
    pub recs: BTreeMap<String, Rec>,
    pub skip_known: u64,
    pub skipped: u64,
}
impl Track {
    pub(super) fn recorded(&self) -> bool {
        self.evidence.first.is_some()
    }
    pub(super) fn ambiguous(&self) -> bool {
        self.names.first.is_some()
    }
    pub(super) fn last_any_positive(&self) -> Option<i64> {
        self.evidence.last_positive
    }
    pub(super) fn candidate(&self) -> bool {
        self.saved || self.playlist || !self.recs.is_empty()
    }
    pub(super) fn rec_count(&self) -> u64 {
        self.recs.values().map(|r| r.count).sum()
    }
    fn note_name(&mut self, m: &Meta, names: &BTreeMap<(String, String), Evidence>) {
        if let Some(n) = m.key().and_then(|k| names.get(&k)) {
            self.names.merge(*n)
        }
    }
    pub(super) fn row(&self, uri: &str) -> Value {
        json!({"uri":uri,"title":self.meta.title,"artist":self.meta.artist,"album":self.meta.album})
    }
}
#[derive(Default)]
pub(super) struct Data {
    pub tracks: BTreeMap<String, Track>,
    pub first: Option<i64>,
    pub last: Option<i64>,
    pub known_positive: u64,
    pub all_positive: u64,
    unknown_positive_times: Vec<i64>,
    pub source: Option<String>,
}
impl Data {
    pub(super) fn coverage(&self) -> Value {
        let (l, k) = match self.source.as_deref() {
            Some("extended") => ("長期履歴", "data.retention.extended"),
            Some("account") => ("通常履歴", "data.retention.account"),
            _ => ("主履歴なし", "data.retention.noSource"),
        };
        json!({"first":self.first.and_then(day),"last":self.last.and_then(day),"knownPositive":self.known_positive,"allPositive":self.all_positive,"unknownPositive":self.unknown_positive_times.len(),"source":self.source,"sourceLabel":l,"sourceLabelKey":k})
    }
}
pub(super) struct Scope {
    pub from: Option<i64>,
    pub before: i64,
    pub historical: bool,
}
pub(super) fn scope(o: &Value) -> Result<Scope, String> {
    let (from, to) = bounds(o)?;
    let as_of = match o.get("asOf") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s.is_empty() => None,
        Some(Value::String(s)) => bounds(&json!({"to":s}))?.1,
        _ => return Err("data.retention.invalidDate".into()),
    };
    let before = to.into_iter().chain(as_of).min().unwrap_or(i64::MAX);
    if from.is_some_and(|f| f >= before) {
        return Err("data.retention.invalidDate".into());
    }
    Ok(Scope {
        from,
        before,
        historical: before != i64::MAX,
    })
}
fn room(len: usize, present: bool, limit: usize) -> Result<(), String> {
    if len >= limit && !present {
        return Err(TOO_LARGE.into());
    }
    Ok(())
}
fn charge(total: &mut usize, old: usize, new: usize, limit: usize) -> Result<(), String> {
    let next = total
        .saturating_sub(old)
        .checked_add(new)
        .ok_or(TOO_LARGE)?;
    if next > limit {
        return Err(TOO_LARGE.into());
    }
    *total = next;
    Ok(())
}
fn track(map: &mut BTreeMap<String, Track>, uri: String) -> Result<&mut Track, String> {
    room(map.len(), map.contains_key(&uri), MAX_IDENTITIES)?;
    Ok(map.entry(uri).or_default())
}
fn merge_meta(t: &mut Track, m: Meta, total: &mut usize) -> Result<(), String> {
    let old = t.meta.bytes();
    t.meta.consider(m);
    charge(total, old, t.meta.bytes(), MAX_TEXT_BYTES)
}

/// The chosen primary source stays the existing application's source policy even
/// when a historical cutoff omits its later events. Secondary history and core
/// logs are used only as earlier/last evidence, never summed into primary listens.
pub(super) fn load(
    c: &Connection,
    scope: &Scope,
    include_recs: bool,
    include_snapshot: bool,
) -> Result<Data, String> {
    let mut d = Data::default();
    d.source = c
        .query_row("SELECT (SELECT source FROM history LIMIT 1)", [], |r| {
            r.get(0)
        })
        .map_err(failure)?;
    let mut names: BTreeMap<(String, String), Evidence> = BTreeMap::new();
    let mut text_bytes = 0usize;
    {
        let mut stmt=c.prepare("SELECT ts,ms,title,artist FROM plays WHERE media='music' AND uri IS NULL AND ts<?1").map_err(failure)?;
        let mut rows = stmt.query([scope.before]).map_err(failure)?;
        while let Some(r) = rows.next().map_err(failure)? {
            let ts: i64 = r.get(0).map_err(failure)?;
            let m = Meta::new(
                r.get(2).map_err(failure)?,
                r.get(3).map_err(failure)?,
                None,
                ts,
                0,
            );
            if let Some(k) = m.key() {
                let ms: Option<i64> = r.get(1).map_err(failure)?;
                let present = names.contains_key(&k);
                room(names.len(), present, MAX_IDENTITIES)?;
                if !present {
                    charge(&mut text_bytes, 0, k.0.len() + k.1.len(), MAX_TEXT_BYTES)?;
                }
                names
                    .entry(k)
                    .or_default()
                    .add(ts, ms.is_some_and(|n| n > 0));
            }
        }
    }
    {
        let mut stmt=c.prepare("SELECT ts,ms,uri,title,artist,album,source,skipped FROM plays WHERE media='music' AND ts<?1").map_err(failure)?;
        let mut rows = stmt.query([scope.before]).map_err(failure)?;
        while let Some(r) = rows.next().map_err(failure)? {
            let ts: i64 = r.get(0).map_err(failure)?;
            let ms: Option<i64> = r.get(1).map_err(failure)?;
            let positive = ms.is_some_and(|n| n > 0);
            let source: String = r.get(6).map_err(failure)?;
            let primary = d.source.as_ref() == Some(&source);
            if primary {
                d.first = min_opt(d.first, ts);
                d.last = max_opt(d.last, ts);
                if positive {
                    d.all_positive += 1;
                    if d.all_positive > MAX_PRIMARY_POSITIVE {
                        return Err(TOO_LARGE.into());
                    }
                }
            }
            let Some(uri) = r
                .get::<_, Option<String>>(2)
                .map_err(failure)?
                .filter(|u| valid_uri(u))
            else {
                if primary && positive {
                    d.unknown_positive_times.push(ts);
                }
                continue;
            };
            let t = track(&mut d.tracks, uri)?;
            t.evidence.add(ts, positive);
            let m = Meta::new(
                r.get(3).map_err(failure)?,
                r.get(4).map_err(failure)?,
                r.get(5).map_err(failure)?,
                ts,
                u8::from(primary),
            );
            t.note_name(&m, &names);
            merge_meta(t, m, &mut text_bytes)?;
            if primary {
                if positive {
                    d.known_positive += 1;
                    t.positive.push(ts)
                }
                if let Some(sk) = r
                    .get::<_, Option<i64>>(7)
                    .map_err(failure)?
                    .filter(|x| *x == 0 || *x == 1)
                {
                    t.skip_known += 1;
                    t.skipped += sk as u64;
                }
            }
        }
    }
    // A strict track URI seen in any medium is already recorded. Video/unknown
    // rows do not become music positives, affect primary coverage, or enter affinity.
    {
        let q=format!("SELECT uri,min(ts) FROM plays WHERE (media IS NULL OR media<>'music') AND ts<?1 AND {VALID} GROUP BY uri");
        let mut stmt = c.prepare(&q).map_err(failure)?;
        let mut rows = stmt.query([scope.before]).map_err(failure)?;
        while let Some(r) = rows.next().map_err(failure)? {
            let uri: String = r.get(0).map_err(failure)?;
            let ts: i64 = r.get(1).map_err(failure)?;
            track(&mut d.tracks, uri)?.evidence.add(ts, false);
        }
    }
    {
        let q=format!("SELECT uri,min(ts),min(CASE WHEN metric='core_played_ms' AND value>0 THEN ts END),max(CASE WHEN metric='core_played_ms' AND value>0 THEN ts END) FROM tech WHERE kind='RawCoreStream' AND metric IN ('event','core_played_ms') AND ts<?1 AND {VALID} GROUP BY uri");
        let mut stmt = c.prepare(&q).map_err(failure)?;
        let mut rows = stmt.query([scope.before]).map_err(failure)?;
        while let Some(r) = rows.next().map_err(failure)? {
            let uri: String = r.get(0).map_err(failure)?;
            let e = Evidence {
                first: r.get(1).map_err(failure)?,
                first_positive: r.get(2).map_err(failure)?,
                last_positive: r.get(3).map_err(failure)?,
            };
            track(&mut d.tracks, uri)?.evidence.merge(e);
        }
    }
    if include_recs {
        let q=format!("SELECT uri,channel,min(ts),count(*) FROM recommendations WHERE ts<?1 AND {VALID} AND channel IN ('release_radar','on_repeat','daylist','dj') GROUP BY uri,channel");
        let mut stmt = c.prepare(&q).map_err(failure)?;
        let mut rows = stmt.query([scope.before]).map_err(failure)?;
        while let Some(r) = rows.next().map_err(failure)? {
            let u: String = r.get(0).map_err(failure)?;
            let channel: String = r.get(1).map_err(failure)?;
            track(&mut d.tracks, u)?.recs.insert(
                channel,
                Rec {
                    first: r.get(2).map_err(failure)?,
                    count: r.get(3).map_err(failure)?,
                },
            );
        }
    }
    // Snapshot metadata is undated; it must not leak into historical generation/evaluation.
    if include_snapshot && !scope.historical {
        for (table, saved) in [("saved", true), ("playlist_items", false)] {
            let q = format!("SELECT uri,title,artist,album FROM {table} WHERE {VALID}");
            let mut stmt = c.prepare(&q).map_err(failure)?;
            let mut rows = stmt.query([]).map_err(failure)?;
            while let Some(r) = rows.next().map_err(failure)? {
                let uri: String = r.get(0).map_err(failure)?;
                let t = track(&mut d.tracks, uri)?;
                let m = Meta::new(
                    r.get(1).map_err(failure)?,
                    r.get(2).map_err(failure)?,
                    r.get(3).map_err(failure)?,
                    i64::MIN,
                    if saved { 1 } else { 0 },
                );
                t.note_name(&m, &names);
                merge_meta(t, m, &mut text_bytes)?;
                t.saved |= saved;
                t.playlist |= !saved;
            }
        }
    }
    d.unknown_positive_times.sort_unstable();
    for t in d.tracks.values_mut() {
        t.positive.sort_unstable();
    }
    Ok(d)
}
pub(super) fn col(key: &str, label: &str, label_key: &str) -> Value {
    json!({"key":key,"label":label,"labelKey":label_key})
}
pub(super) fn base_cols() -> Vec<Value> {
    vec![
        col("title", "曲名", "data.discovery.title"),
        col("artist", "アーティスト", "data.discovery.artist"),
        col("album", "アルバム", "data.discovery.album"),
    ]
}
pub(super) fn stat(label: &str, key: &str, n: u64) -> Value {
    let mut value = json!({"label":label,"labelKey":key,"value":n,"unit":""});
    if matches!(key,"data.retention.discoveryCount" | "data.retention.clearCount" |
      "data.retention.unclearCount" | "data.retention.mature30" | "data.retention.mature90" |
      "data.retention.distinctUri" | "data.retention.gapDistinct") {
        value["unit"] = json!("曲");
        value["unitKey"] = json!("data.listening.unit.tracks");
    }
    // Pair and gap labels already identify their counted entity; do not
    // append "events" to them (which would suggest playback event counts).
    value
}
pub(super) fn part(key: &str, fallback: &str, params: Value) -> Value {
    json!({"key":key,"fallback":fallback,"params":params})
}
fn found(t: &Track, u: &str, q: &str) -> bool {
    q.is_empty()
        || u.to_lowercase().contains(q)
        || [&t.meta.title, &t.meta.artist, &t.meta.album]
            .iter()
            .any(|s| s.as_ref().is_some_and(|s| norm(s).contains(q)))
}
fn within(t: &Track, start: i64, lo_seconds: i64, hi_seconds: i64) -> bool {
    let lo = start.saturating_add(lo_seconds);
    let hi = start.saturating_add(hi_seconds);
    let i = t.positive.partition_point(|x| *x <= lo);
    t.positive.get(i).is_some_and(|x| *x <= hi)
}
fn cohort(s: &Scope, ts: i64) -> bool {
    s.from.is_none_or(|n| ts >= n) && ts < s.before
}
fn unknown_in(d: &Data, lo: i64, hi: i64) -> bool {
    let i = d.unknown_positive_times.partition_point(|x| *x <= lo);
    d.unknown_positive_times.get(i).is_some_and(|x| *x <= hi)
}
// An elapsed window alone is insufficient. A positive exact URI match resolves
// the binary outcome even with missing identities elsewhere; without a match,
// unidentified positive plays could include the target, so no negative.
fn adjudicate(d: &Data, t: i64, lo_days: i64, hi_days: i64, hit: bool) -> (bool, bool) {
    let lo = t.saturating_add(lo_days * DAY);
    let hi = t.saturating_add(hi_days * DAY);
    let mature = d.first.is_some_and(|x| x <= t) && d.last.is_some_and(|x| x >= hi);
    let missing = mature && !hit && (d.known_positive == 0 || unknown_in(d, lo, hi));
    (mature && !missing, missing)
}
#[derive(Default, Clone, Copy)]
struct Rate {
    eligible: u64,
    hits: u64,
    censored: u64,
    identity_incomplete: u64,
}
impl Rate {
    fn add(&mut self, eligible: bool, hit: bool, incomplete: bool) {
        self.identity_incomplete += u64::from(incomplete);
        if eligible {
            self.eligible += 1;
            self.hits += u64::from(hit)
        } else {
            self.censored += 1
        }
    }
    fn json(self) -> Value {
        json!({"eligible":self.eligible,"hits":self.hits,"censored":self.censored,"identityIncomplete":self.identity_incomplete,"value":(self.eligible>0).then(||self.hits as f64/self.eligible as f64)})
    }
}
fn rate_stat(label: &str, key: &str, r: Rate) -> Value {
    json!({"label":label,"labelKey":key,"value":(r.eligible>0).then(||100.*r.hits as f64/r.eligible as f64),"unit":"%","eligible":r.eligible,"hits":r.hits,"censored":r.censored,"identityIncomplete":r.identity_incomplete})
}
fn prior_status(t: &Track, ts: i64, recommendation: bool) -> &'static str {
    if t.evidence.first_positive.is_some_and(|x| x < ts) {
        return if recommendation {
            "positive"
        } else {
            "earlier-positive"
        };
    }
    if recommendation {
        if t.evidence.first.is_some_and(|x| x < ts) {
            return "recorded";
        }
        if t.evidence.first.is_some_and(|x| x == ts) {
            return "simultaneous";
        }
    }
    if t.names.first.is_some_and(|x| x <= ts) {
        return "ambiguous";
    }
    if !t.meta.named() {
        return "name-unknown";
    }
    if recommendation {
        "unrecorded"
    } else {
        "clear"
    }
}
fn status_label(s: &str) -> (&'static str, &'static str) {
    match s {
        "clear" => ("記録内の初回正再生", "data.retention.clear"),
        "earlier-positive" => ("別履歴に先行する正再生", "data.retention.earlierPositive"),
        "unrecorded" => ("初出前URI未記録", "data.retention.unrecorded"),
        "recorded" => ("初出前に記録済（正再生なし）", "data.retention.recorded"),
        "positive" => ("初出前に正再生あり", "data.retention.positive"),
        "simultaneous" => ("同時刻の記録・順序不明", "data.retention.simultaneous"),
        "ambiguous" => ("同名照合保留", "data.retention.ambiguous"),
        "name-unknown" => ("名称不明・照合不可", "data.retention.nameUnknown"),
        _ => ("不明", "data.retention.unknown"),
    }
}
fn status_row(row: &mut Value, s: &str) {
    let (l, k) = status_label(s);
    row["priorStatus"] = json!(s);
    row["priorLabel"] = json!(l);
    row["priorLabelKey"] = json!(k);
}
fn channel_label(s: &str) -> (&'static str, &'static str) {
    match s {
        "release_radar" => ("Release Radar", "data.retention.releaseRadar"),
        "on_repeat" => ("On Repeat", "data.retention.onRepeat"),
        "daylist" => ("daylist", "data.retention.daylist"),
        "dj" => ("DJ", "data.retention.dj"),
        _ => ("不明", "data.retention.unknown"),
    }
}
fn result(
    section: &str,
    o: &Value,
    cols: Vec<Value>,
    rows: Vec<Value>,
    total: usize,
    summary: Vec<Value>,
    data: &Data,
    note: &str,
    note_key: &str,
) -> Value {
    let (off, limit) = pagination(o);
    json!({"view":"retention","section":section,"columns":cols,"rows":rows,"total":total,"offset":off,"limit":limit,
       "summary":summary,"coverage":data.coverage(),"note":note,"noteKey":note_key})
}
const DISC_NOTE:&str="初聴は主履歴で最初に観測した正の再生時間のあるURIです。別履歴・補助ログに先行正再生がある場合、同名のURIなし記録や名称不足は照合保留として集計対象外。30日以内の再聴と30日超〜90日の再聴を分け、観測末尾が各期間を満たした記録内初聴だけを分母にします。未成熟の期間に見えた再生も別表示します。満了後も対象URIが確実に再聴されていれば有効、未一致で窓内にURI不明の正再生があれば判定不足として分母から外します。実際の初聴や空白期間の未再生を断定しません。";
const REC_NOTE:&str="推薦はURI・チャンネルごとの記録内初出。主履歴の観測範囲に入り、7日・30日後まで記録末尾が届いたペアだけを各分母にします。同時刻は前後不明なので後日聴取に含めません。初出前の全履歴・補助記録で正再生/0ms・不明/未記録を区別し、名称照合保留・名称不明は別枠で、名称は指定観測時点までの資料で遡及照合します。後日の正再生のURI一致であり推薦が再生の原因とは言えません。複数チャンネルに同じURIがあるためチャンネルの件数は曲数として合算できません。満了窓内で一致がなくURI不明の正再生がある場合、または履歴全体に有効URIの正再生がない場合は判定不足とし、分母から外します。確実な一致は有効です。";
const RETURN_NOTE:&str="主履歴上、同一URIの正再生間隔が90日以上の区間を1件とし、90日到達日が指定期間のものを表示します。復帰は次の正再生が観測された区間、休眠中は観測末尾まで次がない区間です。同じ曲の複数回の休眠・復帰は別件で、休眠中は未確定です。区間内のURI不明正再生は別表示し、同一URIの実際の休眠を確定しません。ログ外で聴いていないとも断定しません。";
fn discoveries(c: &Connection, o: &Value, s: &Scope, d: &Data) -> Answer {
    let _ = c;
    let q = search(o);
    let (off, limit) = pagination(o);
    let mut entries = Vec::new();
    let (mut clear, mut r30, mut r90) = (0u64, Rate::default(), Rate::default());
    for (u, t) in &d.tracks {
        let Some(&first) = t.positive.first() else {
            continue;
        };
        if !cohort(s, first) || !found(t, u, &q) {
            continue;
        }
        let prior = prior_status(t, first, false);
        let is_clear = prior == "clear";
        let a = within(t, first, 0, 30 * DAY);
        let b = within(t, first, 30 * DAY, 90 * DAY);
        let (ok30, i30) = adjudicate(d, first, 0, 30, a);
        let (ok90, i90) = adjudicate(d, first, 30, 90, b);
        let (e30, e90) = (is_clear && ok30, is_clear && ok90);
        if is_clear {
            clear += 1;
            r30.add(e30, a, i30);
            r90.add(e90, b, i90);
        }
        entries.push((
            first,
            u,
            t,
            prior,
            e30,
            e90,
            a,
            b,
            is_clear && i30,
            is_clear && i90,
        ));
    }
    entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    let total = entries.len();
    let rows = entries
        .into_iter()
        .skip(off)
        .take(limit)
        .map(|(first, u, t, prior, e30, e90, a, b, i30, i90)| {
            let mut r = t.row(u);
            status_row(&mut r, prior);
            r["first"] = json!(day(first));
            r["last"] = json!(t.positive.last().copied().and_then(day));
            r["eligible30"] = json!(e30);
            r["eligible90"] = json!(e90);
            r["repeat30"] = json!(e30.then_some(a));
            r["repeat90"] = json!(e90.then_some(b));
            r["observed30"] = json!(a);
            r["observed90"] = json!(b);
            r["identityIncomplete30"] = json!(i30);
            r["identityIncomplete90"] = json!(i90);
            r
        })
        .collect();
    let mut cols = base_cols();
    cols.extend([
        col("first", "初回正再生日", "data.retention.firstPlay"),
        col("priorLabel", "照合状態", "data.retention.status"),
        col("last", "最終正再生日", "data.retention.lastPlay"),
        col("repeat30", "30日以内の再聴", "data.retention.repeat30"),
        col("repeat90", "30日超〜90日の再聴", "data.retention.repeat90"),
        col("eligible30", "30日観測可能", "data.retention.eligible30"),
        col("eligible90", "90日観測可能", "data.retention.eligible90"),
        col(
            "identityIncomplete30",
            "30日窓のURI照合不足",
            "data.retention.identity30",
        ),
        col(
            "identityIncomplete90",
            "90日窓のURI照合不足",
            "data.retention.identity90",
        ),
        col(
            "observed30",
            "30日以内の観測あり",
            "data.retention.observed30",
        ),
        col(
            "observed90",
            "30日超〜90日の観測あり",
            "data.retention.observed90",
        ),
    ]);
    let summary = vec![
        stat(
            "初回主履歴の正再生URI",
            "data.retention.discoveryCount",
            total as u64,
        ),
        stat("記録内初聴（照合済）", "data.retention.clearCount", clear),
        stat(
            "先行記録または照合保留",
            "data.retention.unclearCount",
            total as u64 - clear,
        ),
        stat(
            "30日判定可能の初聴",
            "data.retention.mature30",
            r30.eligible,
        ),
        stat(
            "90日判定可能の初聴",
            "data.retention.mature90",
            r90.eligible,
        ),
        rate_stat("30日以内の再聴割合", "data.retention.rateRepeat30", r30),
        rate_stat("30日超〜90日の再聴割合", "data.retention.rateRepeat90", r90),
    ];
    let mut v = result(
        "discoveries",
        o,
        cols,
        rows,
        total,
        summary,
        d,
        DISC_NOTE,
        "data.retention.discoveryNote",
    );
    v["rates"] = json!({"repeat30":r30.json(),"repeat90":r90.json()});
    Ok(v)
}
fn recommendations(o: &Value, s: &Scope, d: &Data) -> Answer {
    let q = search(o);
    let (off, limit) = pagination(o);
    let mut entries = Vec::new();
    let (mut r7, mut r30) = (Rate::default(), Rate::default());
    let (mut overlap, mut left_unavailable) = (0u64, 0u64);
    let mut distinct = BTreeSet::new();
    let mut groups: BTreeMap<(&str, &str), (u64, Rate, Rate)> = BTreeMap::new();
    let prior_filter = o.get("prior").and_then(Value::as_str).unwrap_or("all");
    if !matches!(
        prior_filter,
        "all"
            | "unrecorded"
            | "recorded"
            | "positive"
            | "ambiguous"
            | "name-unknown"
            | "simultaneous"
    ) {
        return Err("data.retention.invalidSection".into());
    }
    for (u, t) in &d.tracks {
        if !found(t, u, &q) {
            continue;
        }
        for (ch, rec) in &t.recs {
            let first = rec.first;
            if !cohort(s, first) {
                continue;
            }
            let prior = prior_status(t, first, true);
            if prior_filter != "all" && prior_filter != prior {
                continue;
            }
            let a = within(t, first, 0, 7 * DAY);
            let b = within(t, first, 0, 30 * DAY);
            let (ea, ia) = adjudicate(d, first, 0, 7, a);
            let (eb, ib) = adjudicate(d, first, 0, 30, b);
            r7.add(ea, a, ia);
            r30.add(eb, b, ib);
            let g = groups.entry((ch.as_str(), prior)).or_default();
            g.0 += 1;
            g.1.add(ea, a, ia);
            g.2.add(eb, b, ib);
            let overlapped = t.recs.len() > 1;
            if overlapped {
                overlap += 1
            }
            let left = !d.first.is_some_and(|x| x <= first);
            if left {
                left_unavailable += 1
            }
            distinct.insert(u.as_str());
            entries.push((
                first,
                u,
                t,
                ch.as_str(),
                prior,
                ea,
                eb,
                a,
                b,
                overlapped,
                left,
                rec.count,
                ia,
                ib,
            ));
        }
    }
    entries.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.cmp(b.1))
            .then_with(|| a.3.cmp(b.3))
    });
    let total = entries.len();
    let rows = entries
        .into_iter()
        .skip(off)
        .take(limit)
        .map(
            |(first, u, t, ch, prior, ea, eb, a, b, overlapped, left, count, ia, ib)| {
                let mut r = t.row(u);
                status_row(&mut r, prior);
                let (l, k) = channel_label(ch);
                r["channel"] = json!(ch);
                r["channelLabel"] = json!(l);
                r["channelLabelKey"] = json!(k);
                r["first"] = json!(day(first));
                r["eligible7"] = json!(ea);
                r["eligible30"] = json!(eb);
                r["played7"] = json!(ea.then_some(a));
                r["played30"] = json!(eb.then_some(b));
                r["observed7"] = json!(a);
                r["observed30"] = json!(b);
                r["identityIncomplete7"] = json!(ia);
                r["identityIncomplete30"] = json!(ib);
                r["overlap"] = json!(overlapped);
                r["beforeCoverage"] = json!(left);
                r["appearances"] = json!(count);
                r
            },
        )
        .collect();
    let mut cols = base_cols();
    cols.extend([
        col("channelLabel", "推薦チャンネル", "data.retention.channel"),
        col("first", "初出日", "data.retention.firstExposure"),
        col("priorLabel", "初出前の状態", "data.retention.prior"),
        col("appearances", "推薦掲載枠数", "data.retention.appearances"),
        col("played7", "7日以内の正再生", "data.retention.played7"),
        col("played30", "30日以内の正再生", "data.retention.played30"),
        col("eligible7", "7日観測可能", "data.retention.eligible7"),
        col(
            "identityIncomplete7",
            "7日窓のURI照合不足",
            "data.retention.identity7",
        ),
        col(
            "identityIncomplete30",
            "30日窓のURI照合不足",
            "data.retention.identity30",
        ),
        col("eligible30", "30日観測可能", "data.retention.eligible30"),
        col("observed7", "7日以内の観測あり", "data.retention.observed7"),
        col(
            "observed30",
            "30日以内の観測あり",
            "data.retention.observed30",
        ),
        col(
            "beforeCoverage",
            "主履歴の開始前",
            "data.retention.beforeCoverage",
        ),
        col("overlap", "他チャンネルにも掲載", "data.retention.overlap"),
    ]);
    let summary = vec![
        stat(
            "URI×チャンネル初出",
            "data.retention.recPairs",
            total as u64,
        ),
        stat(
            "異なるURI",
            "data.retention.distinctUri",
            distinct.len() as u64,
        ),
        stat(
            "他チャンネル重複ペア",
            "data.retention.overlapCount",
            overlap,
        ),
        stat(
            "主履歴開始前のペア",
            "data.retention.leftUnavailable",
            left_unavailable,
        ),
        stat("7日判定可能ペア", "data.retention.mature7", r7.eligible),
        stat(
            "30日判定可能ペア",
            "data.retention.mature30Pair",
            r30.eligible,
        ),
        rate_stat("7日内URI一致割合", "data.retention.ratePlayed7", r7),
        rate_stat("30日内URI一致割合", "data.retention.ratePlayed30", r30),
    ];
    let grouped=groups.into_iter().map(|((ch,prior),(n,g7,g30))|{
        let(l,k)=channel_label(ch);let(p,pk)=status_label(prior);
        json!({"channel":ch,"channelLabel":l,"channelLabelKey":k,"priorStatus":prior,"priorLabel":p,"priorLabelKey":pk,
        "count":n,"played7":g7.json(),"played30":g30.json()})
    }).collect::<Vec<_>>();
    let mut v = result(
        "recommendations",
        o,
        cols,
        rows,
        total,
        summary,
        d,
        REC_NOTE,
        "data.retention.recNote",
    );
    v["rates"] = json!({"played7":r7.json(),"played30":r30.json()});
    v["groups"] = json!(grouped);
    Ok(v)
}
fn returns(o: &Value, s: &Scope, d: &Data) -> Answer {
    let q = search(o);
    let (off, limit) = pagination(o);
    let mut entries = Vec::new();
    let mut distinct = BTreeSet::new();
    let mut recovered = 0u64;
    if let Some(last) = d.last {
        for (u, t) in &d.tracks {
            if !found(t, u, &q) || t.positive.is_empty() {
                continue;
            }
            let mut prev = t.positive[0];
            for &next in t.positive.iter().skip(1) {
                if next <= prev {
                    continue;
                }
                let threshold = prev.saturating_add(DORMANT);
                if next >= threshold && cohort(s, threshold) {
                    entries.push((threshold, u, t, prev, Some(next), next));
                    recovered += 1;
                    distinct.insert(u.as_str());
                }
                prev = next;
            }
            let threshold = prev.saturating_add(DORMANT);
            if last >= threshold && cohort(s, threshold) {
                entries.push((threshold, u, t, prev, None, last));
                distinct.insert(u.as_str());
            }
        }
    }
    entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    let total = entries.len();
    let rows = entries
        .into_iter()
        .skip(off)
        .take(limit)
        .map(|(threshold, u, t, prev, returned, end)| {
            let mut r = t.row(u);
            let (status, label, key) = if returned.is_some() {
                ("returned", "復帰を観測", "data.retention.returned")
            } else {
                ("ongoing", "休眠中（観測末尾）", "data.retention.ongoing")
            };
            r["gapStart"] = json!(day(prev));
            r["dormantSince"] = json!(day(threshold));
            r["returnedAt"] = json!(returned.and_then(day));
            r["gapDays"] = json!((end.saturating_sub(prev)) / DAY);
            r["status"] = json!(status);
            r["statusLabel"] = json!(label);
            r["statusLabelKey"] = json!(key);
            r["identityIncomplete"] = json!(unknown_in(d, prev, end));
            r
        })
        .collect();
    let mut cols = base_cols();
    cols.extend([
        col("gapStart", "区間開始の正再生日", "data.retention.gapStart"),
        col("dormantSince", "90日到達日", "data.retention.dormantSince"),
        col("returnedAt", "復帰日", "data.retention.returnedAt"),
        col("gapDays", "空白日数", "data.retention.gapDays"),
        col("statusLabel", "状態", "data.retention.state"),
        col(
            "identityIncomplete",
            "区間内にURI不明の正再生",
            "data.retention.identityGap",
        ),
    ]);
    let summary = vec![
        stat("90日以上の区間数", "data.retention.gaps", total as u64),
        stat(
            "対象の異なるURI",
            "data.retention.gapDistinct",
            distinct.len() as u64,
        ),
        stat("復帰した区間", "data.retention.recovered", recovered),
        stat(
            "休眠中の区間",
            "data.retention.openGaps",
            total as u64 - recovered,
        ),
    ];
    Ok(result(
        "returns",
        o,
        cols,
        rows,
        total,
        summary,
        d,
        RETURN_NOTE,
        "data.retention.returnNote",
    ))
}
pub(super) fn query(c: &Connection, o: &Value) -> Answer {
    let section = match o.get("section") {
        None | Some(Value::Null) => "discoveries",
        Some(Value::String(s)) => s.as_str(),
        _ => return Err("data.retention.invalidSection".into()),
    };
    if !matches!(section, "discoveries" | "recommendations" | "returns") {
        return Err("data.retention.invalidSection".into());
    }
    let s = scope(o)?;
    let d = load(
        c,
        &s,
        section == "recommendations",
        section == "recommendations",
    )?;
    match section {
        "discoveries" => discoveries(c, o, &s, &d),
        "recommendations" => recommendations(o, &s, &d),
        _ => returns(o, &s, &d),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    pub(in crate::analysis) fn db() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE plays(id INTEGER PRIMARY KEY,source TEXT,ts INT,ms INT,media TEXT,uri TEXT,title TEXT,artist TEXT,album TEXT,skipped INT);
          CREATE VIEW history AS SELECT * FROM plays WHERE source=CASE WHEN EXISTS(SELECT 1 FROM plays WHERE source='extended') THEN 'extended' ELSE 'account' END;
          CREATE TABLE tech(uri TEXT,ts INT,kind TEXT,metric TEXT,value REAL,event_id INT);
          CREATE TABLE recommendations(uri TEXT,channel TEXT,ts INT);
          CREATE TABLE saved(uri TEXT,title TEXT,artist TEXT,album TEXT);CREATE TABLE playlist_items(uri TEXT,title TEXT,artist TEXT,album TEXT);
          CREATE TABLE marks(key TEXT PRIMARY KEY);CREATE INDEX p_uri ON plays(uri,ts);CREATE INDEX p_source ON plays(source,ts);").unwrap();
        c
    }
    pub(in crate::analysis) const START: i64 = 1700000000;
    pub(in crate::analysis) fn id(n: i64) -> String {
        format!("spotify:track:{n:022}")
    }
    pub(in crate::analysis) fn play(
        c: &Connection,
        n: Option<i64>,
        source: &str,
        day: i64,
        ms: Option<i64>,
        title: &str,
        artist: &str,
    ) {
        c.execute(
            "INSERT INTO plays(source,ts,ms,media,uri,title,artist) VALUES(?,?,?,'music',?,?,?)",
            params![source, START + day * DAY, ms, n.map(id), title, artist],
        )
        .unwrap();
    }
    pub(in crate::analysis) fn rec(c: &Connection, n: i64, ch: &str, day: i64) {
        c.execute(
            "INSERT INTO recommendations VALUES(?,?,?)",
            params![id(n), ch, START + day * DAY],
        )
        .unwrap();
    }
    pub(in crate::analysis) fn aux(c: &Connection, n: i64, day: i64, positive: Option<i64>) {
        c.execute(
            "INSERT INTO tech VALUES(?,?,'RawCoreStream','event',1,?)",
            params![id(n), START + day * DAY, n],
        )
        .unwrap();
        if let Some(ms) = positive {
            c.execute(
                "INSERT INTO tech VALUES(?,?,'RawCoreStream','core_played_ms',?,?)",
                params![id(n), START + day * DAY, ms, n],
            )
            .unwrap();
        }
    }
    pub(in crate::analysis) fn save(c: &Connection, n: i64, t: &str, a: &str) {
        c.execute("INSERT INTO saved VALUES(?,?,?,NULL)", params![id(n), t, a])
            .unwrap();
    }
    #[test]
    fn first_positive_retention_uses_mature_denominators_and_prior_evidence() {
        let c = db();
        for day in [0, 0, 30, 31, 90] {
            play(&c, Some(1), "extended", day, Some(1), "A", "a")
        }
        play(&c, Some(2), "extended", 100, Some(1), "B", "b");
        play(&c, Some(3), "account", -2, Some(10), "C", "c");
        play(&c, Some(3), "extended", 0, Some(1), "C", "c");
        play(&c, None, "account", -1, Some(0), "D", "d");
        play(&c, Some(4), "extended", 0, Some(1), "D", "d");
        play(&c, Some(5), "extended", -1, Some(0), "E", "e");
        play(&c, Some(5), "extended", 0, Some(1), "E", "e");
        aux(&c, 6, -5, Some(20));
        play(&c, Some(6), "extended", 0, Some(1), "F", "f");
        play(&c, None, "extended", 110, Some(5), "unknown", "x");
        let v = query(&c, &json!({"section":"discoveries","limit":100})).unwrap();
        let rows = v["rows"].as_array().unwrap();
        let find = |n| rows.iter().find(|r| r["uri"] == id(n)).unwrap();
        assert_eq!(find(1)["repeat30"], true);
        assert_eq!(find(1)["repeat90"], true);
        assert!(find(2)["repeat30"].is_null());
        assert_eq!(find(3)["priorStatus"], "earlier-positive");
        assert_eq!(find(4)["priorStatus"], "ambiguous");
        assert_eq!(find(5)["priorStatus"], "clear");
        assert_eq!(find(6)["priorStatus"], "earlier-positive");
        assert_eq!(v["rates"]["repeat30"]["eligible"], 2);
        assert_eq!(v["rates"]["repeat30"]["hits"], 1);
        assert_eq!(v["rates"]["repeat30"]["censored"], 1);
        assert_eq!(v["rates"]["repeat90"]["eligible"], 2);
        assert_eq!(v["coverage"]["allPositive"], 11);
        assert_eq!(v["coverage"]["knownPositive"], 10);
    }
    #[test]
    fn rec_first_per_channel_right_left_censor_and_strict_later() {
        let c = db();
        play(&c, Some(9), "extended", 0, Some(1), "begin", "x");
        play(&c, Some(1), "extended", 0, Some(0), "one", "a");
        rec(&c, 1, "daylist", 1);
        play(&c, Some(1), "extended", 8, Some(1), "one", "a");
        rec(&c, 2, "dj", 2);
        play(&c, Some(2), "extended", 2, Some(5), "same", "b");
        play(&c, Some(2), "extended", 10, Some(1), "same", "b");
        rec(&c, 3, "daylist", 3);
        rec(&c, 3, "daylist", 4);
        rec(&c, 3, "dj", 5);
        play(&c, Some(3), "extended", 30, Some(1), "later", "c");
        rec(&c, 4, "on_repeat", -1);
        play(&c, Some(4), "extended", 1, Some(1), "left", "d");
        rec(&c, 5, "release_radar", 35);
        save(&c, 5, "new", "e");
        play(&c, Some(10), "extended", 40, Some(1), "last", "x");
        let v = query(&c, &json!({"section":"recommendations"})).unwrap();
        let rows = v["rows"].as_array().unwrap();
        let find = |n, ch: &str| {
            rows.iter()
                .find(|r| r["uri"] == id(n) && r["channel"] == ch)
                .unwrap()
        };
        assert_eq!(find(1, "daylist")["priorStatus"], "recorded");
        assert_eq!(find(1, "daylist")["played7"], true);
        assert_eq!(find(2, "dj")["priorStatus"], "simultaneous");
        assert_eq!(find(2, "dj")["played7"], false);
        assert_eq!(find(2, "dj")["played30"], true);
        assert_eq!(find(3, "daylist")["appearances"], 2);
        assert_eq!(find(3, "daylist")["overlap"], true);
        assert_eq!(find(4, "on_repeat")["beforeCoverage"], true);
        assert!(find(4, "on_repeat")["played7"].is_null());
        assert!(find(5, "release_radar")["played7"].is_null());
        assert_eq!(find(5, "release_radar")["priorStatus"], "unrecorded");
        assert_eq!(v["rates"]["played7"]["eligible"], 4);
        assert_eq!(v["rates"]["played7"]["hits"], 1);
        let filtered = query(&c, &json!({"section":"recommendations","prior":"recorded"})).unwrap();
        assert_eq!(filtered["total"], 1);
        let historical = query(
            &c,
            &json!({"section":"recommendations","asOf":day(START+9*DAY)}),
        )
        .unwrap();
        assert!(!historical.to_string().contains("later"));
        assert!(!historical.to_string().contains("new"));
        assert!(historical["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["played30"].is_null()));
    }
    #[test]
    fn dormant_intervals_exact_boundary_and_asof_no_future() {
        let c = db();
        for day in [0, 90, 179, 269] {
            play(&c, Some(1), "extended", day, Some(1), "cycle", "a")
        }
        play(&c, Some(2), "extended", 0, Some(1), "quiet", "b");
        play(&c, Some(3), "extended", 359, Some(0), "tail", "x");
        let v = query(&c, &json!({"section":"returns"})).unwrap();
        assert_eq!(v["total"], 4);
        assert_eq!(
            v["rows"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r["status"] == "returned")
                .count(),
            2
        );
        let old = query(&c, &json!({"section":"returns","asOf":day(START+179*DAY)})).unwrap();
        assert_eq!(old["total"], 2);
        assert_eq!(
            old["rows"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r["status"] == "returned")
                .count(),
            1
        );
        assert!(query(&c, &json!({"section":"unknown"})).is_err());
    }

    #[test]
    fn unknown_positive_identity_cannot_be_a_certain_negative() {
        let c = db();
        play(&c, Some(1), "extended", 0, Some(10), "match", "a");
        play(&c, Some(2), "extended", 0, Some(10), "uncertain", "b");
        play(&c, Some(1), "extended", 5, Some(10), "match", "a");
        play(&c, None, "extended", 8, Some(3), "unknown", "z");
        play(&c, Some(3), "extended", 100, Some(1), "tail", "c");
        let v = query(&c, &json!({"section":"discoveries"})).unwrap();
        let rows = v["rows"].as_array().unwrap();
        let a = rows.iter().find(|r| r["uri"] == id(1)).unwrap();
        let b = rows.iter().find(|r| r["uri"] == id(2)).unwrap();
        assert_eq!(a["repeat30"], true);
        assert_eq!(a["eligible30"], true);
        assert!(b["repeat30"].is_null());
        assert_eq!(b["identityIncomplete30"], true);
        assert_eq!(v["rates"]["repeat30"]["identityIncomplete"], 1);
        assert_eq!(v["coverage"]["unknownPositive"], 1);
        assert_eq!(v["rates"]["repeat30"]["eligible"], 1);
        assert_eq!(v["rates"]["repeat30"]["hits"], 1);
        assert_eq!(b["repeat90"], false); // unknown positive outside the 31–90-day window
        let c = db();
        play(&c, None, "account", 0, Some(1), "first", "x");
        play(&c, None, "account", 50, Some(1), "last", "x");
        rec(&c, 5, "dj", 1);
        save(&c, 5, "candidate", "z");
        let v = query(&c, &json!({"section":"recommendations"})).unwrap();
        assert_eq!(v["rates"]["played7"]["eligible"], 0);
        assert!(v["rates"]["played7"]["value"].is_null());
        assert_eq!(v["rows"][0]["identityIncomplete7"], true);
        assert!(v["rows"][0]["played7"].is_null());
    }

    #[test]
    fn nonmusic_track_uri_is_prior_record_but_not_music_positive() {
        let c = db();
        play(&c, Some(9), "extended", 0, Some(10), "first", "x");
        play(&c, Some(9), "extended", 40, Some(10), "last", "x");
        c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist) VALUES('extended',?,100,'video',?,'video title','v')",params![START,id(1)]).unwrap();
        rec(&c, 1, "dj", 1);
        save(&c, 1, "video title", "v");
        let v = query(&c, &json!({"section":"recommendations"})).unwrap();
        assert_eq!(v["rows"][0]["priorStatus"], "recorded");
        assert_eq!(v["rows"][0]["played7"], false);
        assert_eq!(v["coverage"]["allPositive"], 2);
        assert_eq!(v["coverage"]["knownPositive"], 2);
        let d = load(&c, &scope(&json!({})).unwrap(), true, true).unwrap();
        assert!(d.tracks[&id(1)].recorded() && d.tracks[&id(1)].positive.is_empty());
        // A future non-music record must not affect a point-in-time evidence set.
        rec(&c, 2, "dj", 1);
        c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist) VALUES('extended',?,100,'unknown',?,'future','f')",params![START+10*DAY,id(2)]).unwrap();
        let prior = load(
            &c,
            &scope(&json!({"asOf":day(START+5*DAY)})).unwrap(),
            true,
            true,
        )
        .unwrap();
        assert!(!prior.tracks[&id(2)].recorded());
    }

    #[test]
    fn explicit_resource_budget_rejects_instead_of_truncating() {
        assert!(room(2, true, 2).is_ok());
        assert_eq!(room(2, false, 2).unwrap_err(), TOO_LARGE);
        let mut bytes = 90;
        charge(&mut bytes, 30, 40, 100).unwrap();
        assert_eq!(bytes, 100);
        assert_eq!(charge(&mut bytes, 0, 1, 100).unwrap_err(), TOO_LARGE);
        assert_eq!(bytes, 100);
    }
}
