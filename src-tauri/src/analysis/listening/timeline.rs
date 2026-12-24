//! Bounded calendar series for the overview chart. The existing paged overview is unchanged.
use super::{choice, cols, err, midnight_jst, stat, sval, Filters, Out, BASE_NOTE};
use chrono::{Datelike, Days, NaiveDate};
use rusqlite::{params_from_iter, Connection};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const SECONDS_PER_DAY: i64 = 86400;
const MAX_MONTHS: usize = 1200;
const MAX_FINE: usize = 400;
const NOTE:&str="全レールは外側の条件に対応する月別の記録です。選択範囲の集計単位は暦月、月曜始まりの週、日本時間の日。再生時間は記録時刻に紐づけ、日をまたぐ記録を推定分割しません。記録がない期間を実際に聴かなかった証拠にはしません。記録なし・履歴の観測範囲外・全件の時間不明は時間を空欄、不明と既知の混在は既知時間だけを合計します。";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    from: NaiveDate,
    to: NaiveDate,
}
impl Span {
    fn value(self) -> Value {
        json!({"from":self.from.to_string(),"to":self.to.to_string()})
    }
    fn intersect(self, other: Self) -> Option<Self> {
        let from = self.from.max(other.from);
        let to = self.to.min(other.to);
        (from <= to).then_some(Self { from, to })
    }
    fn days(self) -> i64 {
        self.to.signed_duration_since(self.from).num_days() + 1
    }
}
fn overflow() -> String {
    "表示期間の暦境界を計算できません。".into()
}
fn date(s: &str) -> Out<NaiveDate> {
    // Reuse the exact same strict Gregorian/JST date validation as the old history/overview.
    midnight_jst(s)?;
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| overflow())
}
fn date_opt(o: &Value, key: &str) -> Out<Option<NaiveDate>> {
    sval(o, key)?.as_deref().map(date).transpose()
}
fn plus(d: NaiveDate, n: u64) -> Out<NaiveDate> {
    d.checked_add_days(Days::new(n)).ok_or_else(overflow)
}
fn minus(d: NaiveDate, n: u64) -> Out<NaiveDate> {
    d.checked_sub_days(Days::new(n)).ok_or_else(overflow)
}
fn month_start(d: NaiveDate) -> Out<NaiveDate> {
    d.with_day(1).ok_or_else(overflow)
}
fn next_month(d: NaiveDate) -> Out<NaiveDate> {
    let (year, month) = if d.month() == 12 {
        (d.year() + 1, 1)
    } else {
        (d.year(), d.month() + 1)
    };
    NaiveDate::from_ymd_opt(year, month, 1).ok_or_else(overflow)
}
fn month_end(d: NaiveDate) -> Out<NaiveDate> {
    minus(next_month(d)?, 1)
}
fn month_span(s: &str) -> Out<Span> {
    if s.len() != 7 {
        return Err("月は YYYY-MM で指定してください。".into());
    }
    let from = date(&format!("{s}-01"))?;
    Ok(Span {
        from,
        to: month_end(from)?,
    })
}
fn day_of_utc(ts: i64) -> Out<NaiveDate> {
    let shifted = ts.checked_add(32400).ok_or_else(overflow)?;
    let d = chrono::DateTime::from_timestamp(shifted, 0)
        .ok_or_else(overflow)?
        .date_naive();
    if !(1..=9999).contains(&d.year()) {
        return Err(overflow());
    }
    Ok(d)
}
fn coverage(c: &Connection) -> Out<Option<Span>> {
    let (first, last): (Option<i64>, Option<i64>) = c
        .query_row("SELECT min(ts),max(ts) FROM history", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(err)?;
    match (first, last) {
        (Some(a), Some(b)) => Ok(Some(Span {
            from: day_of_utc(a)?,
            to: day_of_utc(b)?,
        })),
        _ => Ok(None),
    }
}
fn domain_for(coverage: Span, from: Option<NaiveDate>, to: Option<NaiveDate>) -> Out<Span> {
    let mut a = from.unwrap_or(month_start(coverage.from)?);
    let mut b = to.unwrap_or(month_end(coverage.to)?);
    // An explicit one-sided filter outside observations still has a well-defined calendar
    // domain, but does not turn unknown time into zeros.
    if a > b {
        if from.is_some() && to.is_none() {
            b = month_end(a)?;
        } else if from.is_none() && to.is_some() {
            a = month_start(b)?;
        } else {
            return Err("開始日は終了日以前にしてください。".into());
        }
    }
    let months = (b.year() - a.year()) as i64 * 12 + b.month() as i64 - a.month() as i64 + 1;
    if months > MAX_MONTHS as i64 {
        return Err("月別の表示期間は100年以内に絞ってください。".into());
    }
    Ok(Span { from: a, to: b })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grain {
    Month,
    Week,
    Day,
}
impl Grain {
    fn name(self) -> &'static str {
        match self {
            Self::Month => "month",
            Self::Week => "week",
            Self::Day => "day",
        }
    }
    fn sql(self) -> &'static str {
        match self{
            Self::Month=>"strftime('%Y-%m',ts,'unixepoch','+9 hours')",
            Self::Week=>"date(ts,'unixepoch','+9 hours',printf('-%d days',(cast(strftime('%w',ts,'unixepoch','+9 hours') AS integer)+6)%7))",
            Self::Day=>"date(ts,'unixepoch','+9 hours')",
        }
    }
    fn floor(self, d: NaiveDate) -> Out<NaiveDate> {
        match self {
            Self::Month => month_start(d),
            Self::Week => minus(d, d.weekday().num_days_from_monday() as u64),
            Self::Day => Ok(d),
        }
    }
    fn next(self, d: NaiveDate) -> Out<NaiveDate> {
        match self {
            Self::Month => next_month(d),
            Self::Week => plus(d, 7),
            Self::Day => plus(d, 1),
        }
    }
    fn key(self, d: NaiveDate) -> String {
        if self == Self::Month {
            format!("{:04}-{:02}", d.year(), d.month())
        } else {
            d.to_string()
        }
    }
    fn select(raw: &str, span: Span, clicked: bool) -> Self {
        if clicked {
            return Self::Day;
        }
        match raw {
            "month" => Self::Month,
            "week" => Self::Week,
            "day" => Self::Day,
            _ if span.days() <= 62 => Self::Day,
            _ if span.days() <= 126 => Self::Week,
            _ => Self::Month,
        }
    }
}
fn bins(span: Span, grain: Grain) -> Out<Vec<(String, Span)>> {
    let max = if grain == Grain::Month {
        MAX_MONTHS
    } else {
        MAX_FINE
    };
    let mut at = grain.floor(span.from)?;
    let mut out = Vec::new();
    while at <= span.to {
        if out.len() >= max {
            return Err(
                "日別・週別の表示期間が長すぎます。スライダーを狭めるか月別表示にしてください。"
                    .into(),
            );
        }
        let next = grain.next(at)?;
        // The bin key is the calendar period; from/to are only the selected part of it.
        out.push((
            grain.key(at),
            Span {
                from: at.max(span.from),
                to: minus(next, 1)?.min(span.to),
            },
        ));
        at = next;
    }
    Ok(out)
}
#[derive(Clone, Default)]
struct Totals {
    ms: Option<i64>,
    events: i64,
    plays: i64,
    days: i64,
    zero: i64,
    missing: i64,
}
impl Totals {
    fn add(&mut self, o: &Self) -> Out<()> {
        if let Some(ms) = o.ms {
            self.ms = Some(self.ms.unwrap_or(0).checked_add(ms).ok_or_else(overflow)?);
        }
        self.events += o.events;
        self.plays += o.plays;
        self.days += o.days;
        self.zero += o.zero;
        self.missing += o.missing;
        Ok(())
    }
    fn summary(&self) -> Vec<Value> {
        vec![
            stat("再生時間", json!(self.ms), "ms"),
            stat("再生（0ms超）", json!(self.plays), "回"),
            stat("再生した日", json!(self.days), "日"),
            stat("履歴記録", json!(self.events), "件"),
            stat("0msの記録", json!(self.zero), "件"),
            stat("時間不明", json!(self.missing), "件"),
        ]
    }
}
fn grouped(
    c: &Connection,
    o: &Value,
    span: Span,
    grain: Grain,
    observed: Span,
) -> Out<(Vec<Value>, Totals)> {
    // Check bounded result size BEFORE querying; no large day-level payload can be built.
    let calendar = bins(span, grain)?;
    let mut f = Filters::history(o, true)?;
    let lo = f.arg(midnight_jst(&span.from.to_string())?);
    let hi = f.arg(midnight_jst(&span.to.to_string())? + SECONDS_PER_DAY);
    f.terms.push(format!("ts>={lo}"));
    f.terms.push(format!("ts<{hi}"));
    let sql=format!("SELECT {} k,count(*) events,count(CASE WHEN ms>0 THEN 1 END) plays,sum(CASE WHEN ms>=0 THEN ms END) ms,count(CASE WHEN ms=0 THEN 1 END) zero,count(CASE WHEN ms IS NULL OR ms<0 THEN 1 END) missing,count(DISTINCT CASE WHEN ms>0 THEN date(ts,'unixepoch','+9 hours') END) days FROM history{} GROUP BY k",grain.sql(),f.sql());
    let mut st = c.prepare(&sql).map_err(err)?;
    let rows = st
        .query_map(params_from_iter(&f.args), |r| {
            Ok((
                r.get::<_, String>(0)?,
                Totals {
                    events: r.get(1)?,
                    plays: r.get(2)?,
                    ms: r.get(3)?,
                    zero: r.get(4)?,
                    missing: r.get(5)?,
                    days: r.get(6)?,
                },
            ))
        })
        .map_err(err)?;
    let mut totals_by_key = rows
        .collect::<rusqlite::Result<BTreeMap<String, Totals>>>()
        .map_err(err)?;
    let mut result = Vec::with_capacity(calendar.len());
    let mut overall = Totals::default();
    for (key, period) in calendar {
        let data = totals_by_key.remove(&key).unwrap_or_default();
        let covered = period.intersect(observed);
        let partial_coverage = covered.is_some_and(|x| x != period);
        let status = if data.events == 0 {
            if covered.is_some() {
                "empty"
            } else {
                "outside"
            }
        } else if data.ms.is_none() {
            "unknown"
        } else if data.missing > 0 {
            "partial"
        } else {
            "known"
        };
        let ms = data.ms;
        let status_label = match status {
            "empty" => "記録なし",
            "outside" => "観測範囲外",
            "unknown" => "時間不明",
            "partial" => "一部時間不明",
            _ => "時間記録あり",
        };
        overall.add(&data)?;
        result.push(json!({"key":key,"from":period.from.to_string(),"to":period.to.to_string(),
            "ms":ms,"plays":data.plays,"events":data.events,"zero":data.zero,"missing":data.missing,
            "days":data.days,"status":status,"statusLabel":status_label,"partialCoverage":partial_coverage}));
    }
    // All returned SQL groups must land in a calendar bin exactly once.
    if !totals_by_key.is_empty() {
        return Err("集計結果と暦の対応を確認できませんでした。".into());
    }
    Ok((result, overall))
}
pub(super) fn query(c: &Connection, o: &Value) -> Out<Value> {
    // Validate filters regardless of whether data exists.
    Filters::history(o, true)?;
    let wanted = choice(o, "grain", &["auto", "month", "week", "day"], "auto")?;
    let outer_from = date_opt(o, "from")?;
    let outer_to = date_opt(o, "to")?;
    let requested_from = date_opt(o, "rangeFrom")?;
    let requested_to = date_opt(o, "rangeTo")?;
    if matches!((requested_from,requested_to),(Some(a),Some(b)) if a>b) {
        return Err("選択範囲の開始日は終了日以前にしてください。".into());
    }
    let clicked = sval(o, "month")?.as_deref().map(month_span).transpose()?;
    let columns = cols(&[
        ("key", "期間（JST）", "text"),
        ("from", "開始日", "text"),
        ("to", "終了日", "text"),
        ("ms", "再生時間", "duration"),
        ("plays", "再生", "number"),
        ("events", "履歴記録", "number"),
        ("zero", "0ms", "number"),
        ("missing", "時間不明", "number"),
        ("statusLabel", "記録の状態", "text"),
    ]);
    let note = format!("{BASE_NOTE} {NOTE}");
    let Some(observed) = coverage(c)? else {
        return Ok(
            json!({"view":"timeline","domain":null,"range":null,"coverage":null,"grain":if clicked.is_some(){"day"}else if wanted=="auto"{"month"}else{wanted},"rail":[],"rows":[],"columns":columns,"summary":Totals::default().summary(),"note":note,"total":0,"offset":0,"limit":0}),
        );
    };
    let domain = domain_for(observed, outer_from, outer_to)?;
    let requested = Span {
        from: requested_from.unwrap_or(domain.from),
        to: requested_to.unwrap_or(domain.to),
    };
    let mut range = domain
        .intersect(requested)
        .ok_or_else(|| "選択範囲が表示可能な期間と重なりません。".to_string())?;
    if let Some(month) = clicked {
        // The visible month's bar can be partial at a slider or outer-filter boundary.
        // Its drilled-down days must represent exactly the same period and sum.
        range = range
            .intersect(month)
            .ok_or_else(|| "選択した月が現在の表示範囲と重なりません。".to_string())?;
    }
    let grain = Grain::select(wanted, range, clicked.is_some());
    // Validate explicit fine-grain range before doing the full rail scan.
    bins(range, grain)?;
    let (rail, rail_total) = grouped(c, o, domain, Grain::Month, observed)?;
    let (rows, totals) = if range == domain && grain == Grain::Month {
        (rail.clone(), rail_total)
    } else {
        grouped(c, o, range, grain, observed)?
    };
    let count = rows.len();
    Ok(
        json!({"view":"timeline","domain":domain.value(),"range":range.value(),"coverage":observed.value(),
        "grain":grain.name(),"rail":rail,"rows":rows,"summary":totals.summary(),"columns":columns,
        "note":note,"total":count,"offset":0,"limit":count}),
    )
}

#[cfg(test)]
mod tests;
