//! Low-cost, date-filter-independent recording bounds for explicit tail periods.
//! No raw events are returned. The primary history view already excludes duplicates
//! between overlapping standard and extended exports.
use rusqlite::Connection;
use serde_json::{json, Value};

pub fn query(c: &Connection, opts: &Value) -> Result<Value, String> {
    if !opts.is_object() {
        return Err("期間の基準が不正です。".into());
    }
    let scope = match opts.get("scope") {
        None | Some(Value::Null) => "listening",
        Some(Value::String(s)) => s.as_str(),
        _ => return Err("記録の基準が不正です。".into()),
    };
    let media = match opts.get("media") {
        None | Some(Value::Null) => "all",
        Some(Value::String(s)) => s.as_str(),
        _ => return Err("種別が不正です。".into()),
    };
    if !matches!(
        media,
        "all" | "music" | "podcast" | "audiobook" | "video" | "unknown"
    ) {
        return Err("種別が不正です。".into());
    }
    let bounds:(Option<String>,Option<String>)=match scope {
        "listening"=>c.query_row(
            "SELECT date(min(ts),'unixepoch','+9 hours'),date(max(ts),'unixepoch','+9 hours') FROM history WHERE ?1='all' OR media=?1",
            [media],|r|Ok((r.get(0)?,r.get(1)?))
        ),
        // Each event may have multiple metrics, but MIN/MAX is invariant to
        // those additional observations. Do not use history dates for technical logs.
        "technical"=>c.query_row(
            "SELECT date(min(ts),'unixepoch','+9 hours'),date(max(ts),'unixepoch','+9 hours') FROM tech",
            [],|r|Ok((r.get(0)?,r.get(1)?))
        ),
        _=>return Err("記録の基準が不正です。".into())
    }.map_err(|_|"記録の期間を確認できません。")?;
    Ok(
        json!({"from":bounds.0,"to":bounds.1,"scope":scope,"media":if scope=="technical"{"all"}else{media}}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tail_date_is_primary_jst_and_media_specific() {
        let c = Connection::open_in_memory().unwrap();
        crate::ingest::init(&c).unwrap();
        assert_eq!(
            query(&c, &json!({"scope":"listening"})).unwrap()["to"],
            Value::Null
        );
        // 2025-12-31T14:59Z and 15:00Z cross the JST year boundary.
        c.execute("INSERT INTO plays(source,ts,media) VALUES('extended',1767193140,'music'),('extended',1767193200,'music'),('extended',1767279600,'podcast'),('account',1893456000,'music')",[]).unwrap();
        let music = query(
            &c,
            &json!({"scope":"listening","media":"music","from":"2050-01-01"}),
        )
        .unwrap();
        assert_eq!(music["from"], "2025-12-31");
        assert_eq!(music["to"], "2026-01-01");
        let all = query(&c, &json!({"scope":"listening","media":"all"})).unwrap();
        assert_eq!(all["to"], "2026-01-02");
        assert_eq!(
            query(&c, &json!({"scope":"listening","media":"video"})).unwrap()["to"],
            Value::Null
        );
    }
    #[test]
    fn technical_does_not_use_history_as_default() {
        let c = Connection::open_in_memory().unwrap();
        crate::ingest::init(&c).unwrap();
        c.execute(
            "INSERT INTO plays(source,ts,media) VALUES('extended',1767193200,'music')",
            [],
        )
        .unwrap();
        c.execute("INSERT INTO tech(event_id,ts,kind,metric,value) VALUES(1,1735686000,'fixture','event',null),(1,1735686000,'fixture','value',10)",[]).unwrap();
        let t = query(&c, &json!({"scope":"technical"})).unwrap();
        assert_eq!(t["from"], "2025-01-01");
        assert_eq!(t["to"], "2025-01-01");
        assert!(query(&c, &json!({"scope":"invalid"})).is_err());
    }
}
