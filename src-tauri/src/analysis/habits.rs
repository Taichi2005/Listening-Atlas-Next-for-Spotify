//! Read-only habits over normalized primary playback history. No external data.
use super::listening::{cols,err,integer,midnight_jst,records,stat,sval,Filters,Page,Out};
use chrono::{Datelike,Days,NaiveDate};
use rusqlite::{params_from_iter,Connection};
use serde_json::{json,Map,Value};
use std::collections::BTreeMap;

pub(super) const DAY:i64=86400;
pub(super) const TRACK_KEY:&str="CASE WHEN nullif(uri,'') IS NOT NULL THEN 'uri|'||uri ELSE printf('fields|%Q|%Q|%Q|%Q',media,title,artist,album) END";
pub(super) const ARTIST_KEY:&str="printf('artist|%Q|%Q',media,artist)";
pub(super) const ALBUM_KEY:&str="printf('album|%Q|%Q|%Q',media,artist,album)";
pub(super) const TRACK_VALID:&str="(nullif(uri,'') IS NOT NULL OR nullif(title,'') IS NOT NULL)";
pub(super) const METRICS:&str="count(*) events,count(CASE WHEN ms>0 THEN 1 END) plays,count(CASE WHEN ms>=30000 THEN 1 END) plays30,sum(CASE WHEN ms>=0 THEN ms END) ms,count(CASE WHEN ms=0 THEN 1 END) zero,count(CASE WHEN ms IS NULL OR ms<0 THEN 1 END) missing,count(CASE WHEN skipped IN(0,1) THEN 1 END) skippedKnown,count(CASE WHEN skipped=1 THEN 1 END) skippedTrue,count(CASE WHEN shuffle IN(0,1) THEN 1 END) shuffleKnown,count(CASE WHEN shuffle=1 THEN 1 END) shuffleTrue,count(CASE WHEN offline IN(0,1) THEN 1 END) offlineKnown,count(CASE WHEN offline=1 THEN 1 END) offlineTrue";
const NOTE:&str="長期履歴優先、通常履歴を加算しません。日本時間の記録終了時刻に全再生時間を紐づけ、日またぎを推定分割しません。0ms・欠測・記録なし・観測範囲外は別扱いです。曜日時間の該当枠は観測前後を除いた暦上の枠であり連続記録を保証しません。セッションは正時間の記録を終了時刻順に並べ、隣の記録との差が設定分を超えると分割します。実際の開始時刻・無音・連続再生時間を推定しません。期間端で切れ、各フラグの割合は記録がある分だけを分母にします。";

pub(super) fn calendar_err()->String{"暦の計算範囲を超えています。".into()}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct Span{pub from:NaiveDate,pub to:NaiveDate}
impl Span{
    pub(super) fn value(self)->Value{json!({"from":self.from.to_string(),"to":self.to.to_string()})}
    pub(super) fn days(self)->i64{self.to.signed_duration_since(self.from).num_days()+1}
    pub(super) fn intersect(self,b:Self)->Option<Self>{let from=self.from.max(b.from);let to=self.to.min(b.to);(from<=to).then_some(Self{from,to})}
    pub(super) fn bounds(self)->Out<(i64,i64)>{Ok((midnight_jst(&self.from.to_string())?,midnight_jst(&self.to.to_string())?.checked_add(DAY).ok_or_else(calendar_err)?))}
}
#[derive(Clone,Copy)]
pub(super) struct Observed{pub span:Span,pub first:i64,pub last:i64}
pub(super) fn plus(d:NaiveDate,n:u64)->Out<NaiveDate>{d.checked_add_days(Days::new(n)).ok_or_else(calendar_err)}
pub(super) fn minus(d:NaiveDate,n:u64)->Out<NaiveDate>{d.checked_sub_days(Days::new(n)).ok_or_else(calendar_err)}
pub(super) fn date(s:&str)->Out<NaiveDate>{midnight_jst(s)?;NaiveDate::parse_from_str(s,"%Y-%m-%d").map_err(|_|calendar_err())}
pub(super) fn date_opt(o:&Value,k:&str)->Out<Option<NaiveDate>>{sval(o,k)?.as_deref().map(date).transpose()}
pub(super) fn day_at(ts:i64)->Out<NaiveDate>{
    let shifted=ts.checked_add(32400).ok_or_else(calendar_err)?;
    let d=chrono::DateTime::from_timestamp(shifted,0).ok_or_else(calendar_err)?.date_naive();
    if !(1..=9999).contains(&d.year()){return Err(calendar_err());}Ok(d)
}
pub(super) fn observed(c:&Connection)->Out<Option<Observed>>{
    let (a,b):(Option<i64>,Option<i64>)=c.query_row("SELECT min(ts),max(ts) FROM history",[],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;
    match(a,b){(Some(first),Some(last))=>Ok(Some(Observed{span:Span{from:day_at(first)?,to:day_at(last)?},first,last})),_=>Ok(None)}
}
pub(super) fn range(o:&Value,obs:Option<Observed>)->Out<Option<Span>>{
    let from=date_opt(o,"from")?; let to=date_opt(o,"to")?;
    if matches!((from,to),(Some(a),Some(b)) if a>b){return Err("開始日は終了日以前にしてください。".into());}
    let Some(obs)=obs else{return Ok(None);};
    let mut a=from.unwrap_or(obs.span.from);let mut b=to.unwrap_or(obs.span.to);
    if a>b{if from.is_some()&&to.is_none(){b=a;}else if from.is_none()&&to.is_some(){a=b;}}
    Ok(Some(Span{from:a,to:b}))
}
pub(super) fn covered_days(s:Span,obs:Option<Observed>)->i64{obs.and_then(|o|s.intersect(o.span)).map_or(0,Span::days)}
pub(super) fn scoped(o:&Value,s:Option<Span>)->Out<Filters>{
    let mut v=if o.is_object(){o.clone()}else{json!({})};
    if let Some(s)=s{v["from"]=json!(s.from.to_string());v["to"]=json!(s.to.to_string());}
    // Common media, URI, literal search and inclusive JST date filters are shared with existing analysis.
    Filters::history(&v,true)
}
pub(super) fn bare(o:&Value)->Out<Filters>{
    let mut v=if o.is_object(){o.clone()}else{json!({})};
    if let Some(m)=v.as_object_mut(){m.remove("from");m.remove("to");}
    Filters::history(&v,true)
}
pub(super) fn add_span(f:&mut Filters,s:Span)->Out<()>{
    let (lo,hi)=s.bounds()?;let a=f.arg(lo);let b=f.arg(hi);
    f.terms.push(format!("ts>={a}"));f.terms.push(format!("ts<{b}"));Ok(())
}
pub(super) fn stats(c:&Connection,f:&Filters,span:Option<Span>,obs:Option<Observed>)->Out<Value>{
    let sql=format!("SELECT {METRICS},count(DISTINCT CASE WHEN ms>0 THEN date(ts,'unixepoch','+9 hours') END) days,count(DISTINCT CASE WHEN ms>0 AND {TRACK_VALID} THEN {TRACK_KEY} END) uniqueTracks,count(DISTINCT CASE WHEN ms>0 AND media='music' AND {TRACK_VALID} THEN {TRACK_KEY} END) uniqueMusicTracks,count(DISTINCT CASE WHEN ms>0 AND nullif(artist,'') IS NOT NULL THEN {ARTIST_KEY} END) uniqueArtists,count(DISTINCT CASE WHEN ms>0 AND nullif(album,'') IS NOT NULL THEN {ALBUM_KEY} END) uniqueAlbums,datetime(min(ts),'unixepoch','+9 hours') firstAt,datetime(max(ts),'unixepoch','+9 hours') lastAt,count(CASE WHEN media='music' THEN 1 END) musicEvents,count(CASE WHEN media!='music' THEN 1 END) nonMusicEvents,sum(CASE WHEN media='music' AND ms>=0 THEN ms END) musicMs,sum(CASE WHEN media!='music' AND ms>=0 THEN ms END) nonMusicMs,min(source) source FROM history{}",f.sql());
    let mut r=records(c,&sql,&f.args)?.remove(0);
    let days=span.map_or(0,Span::days);let covered=span.map_or(0,|s|covered_days(s,obs));
    let m=r["ms"].as_i64().map(|x|x as f64);
    // A partially observed calendar period must not be presented as a complete-period average.
    r["calendarDays"]=json!(days);r["coveredDays"]=json!(covered);
    r["msPerCalendarDay"]=json!(if days>0&&days==covered{m.map(|m|m/days as f64)}else{None});
    r["msPerCoveredDay"]=json!(if covered>0{m.map(|m|m/covered as f64)}else{None});
    let active=r["days"].as_i64().unwrap_or(0);r["msPerActiveDay"]=json!(if active>0{m.map(|m|m/active as f64)}else{None});
    Ok(r)
}
pub(super) fn put_key(v:&mut Value,field:&str,key:&str){if v.get(field).is_some_and(Value::is_string){v[format!("{field}Key")]=json!(key);}}
pub(super) fn stat_key(label:&str,key:&str,v:Value,unit:&str)->Value{
    let mut r=stat(label,v,unit);put_key(&mut r,"label",key);
    if let Some(u)=match unit{"回"=>Some("data.listening.unit.times"),"件"=>Some("data.listening.unit.records"),"日"=>Some("data.listening.unit.days"),"曲"=>Some("data.listening.unit.tracks"),"組"=>Some("data.listening.unit.groups"),"枚"=>Some("data.listening.unit.albums"),_=>None}{put_key(&mut r,"unit",u);}
    r
}
pub(super) fn summary(r:&Value)->Vec<Value>{
    vec![
        stat_key("再生時間","data.listening.label.playtime",r["ms"].clone(),"ms"),
        stat_key("再生（0ms超）","data.listening.label.plays_positive",r["plays"].clone(),"回"),
        stat_key("30秒以上","data.listening.label.plays30",r["plays30"].clone(),"回"),
        stat_key("再生した日","data.listening.label.active_days",r["days"].clone(),"日"),
        stat_key("観測範囲内の日数","data.habits.covered_days",r["coveredDays"].clone(),"日"),
        stat_key("暦日当たり（全日観測範囲内）","data.habits.per_calendar_day",r["msPerCalendarDay"].clone(),"ms"),
        stat_key("観測範囲内の日当たり","data.habits.per_covered_day",r["msPerCoveredDay"].clone(),"ms"),
        stat_key("履歴記録","data.listening.label.events",r["events"].clone(),"件"),
        stat_key("0msの記録","data.listening.label.zero_records",r["zero"].clone(),"件"),
        stat_key("時間不明","data.listening.label.unknown_duration",r["missing"].clone(),"件"),
        stat_key("区別できる作品数","data.habits.unique_works",r["uniqueTracks"].clone(),"曲"),
        stat_key("名義グループ数","data.habits.unique_artists",r["uniqueArtists"].clone(),"組"),
        stat_key("盤グループ数","data.habits.unique_albums",r["uniqueAlbums"].clone(),"枚"),
    ]
}
pub(super) fn empty_metrics()->Value{json!({"events":0,"plays":0,"plays30":0,"ms":null,"zero":0,"missing":0,"skippedKnown":0,"skippedTrue":0,"shuffleKnown":0,"shuffleTrue":0,"offlineKnown":0,"offlineTrue":0})}
pub(super) fn status(row:&mut Value,eligible:bool){
    let s=if row["events"].as_i64().unwrap_or(0)==0{if eligible{"empty"}else{"outside"}}else if row["ms"].is_null(){"unknown"}else if row["missing"].as_i64().unwrap_or(0)>0{"partial"}else{"known"};
    let label=match s{"empty"=>"記録なし","outside"=>"観測範囲外","unknown"=>"時間不明","partial"=>"一部時間不明",_=>"時間記録あり"};
    row["status"]=json!(s);row["statusLabel"]=json!(label);put_key(row,"statusLabel",&format!("data.timeline.{s}"));
}
fn flag_ratios(row:&mut Value){
    for prefix in ["skipped","shuffle","offline"]{
        let a=row[format!("{prefix}True")].as_i64().unwrap_or(0);let b=row[format!("{prefix}Known")].as_i64().unwrap_or(0);
        row[format!("{prefix}Rate")]=json!(if b>0{Some(a as f64/b as f64)}else{None});
    }
}
fn slots(s:Option<Span>,obs:Option<Observed>,weekday:u32,hour:u32)->Out<i64>{
    let (Some(s),Some(obs))=(s,obs)else{return Ok(0);};
    let (a,b)=s.bounds()?;let lo=a.max(obs.first);let hi=b.min(obs.last.saturating_add(1));
    if lo>=hi{return Ok(0);}
    let day=day_at(lo)?;let dist=(weekday+7-day.weekday().num_days_from_monday())%7;
    let first=plus(day,dist as u64)?;
    if first>day_at(hi-1)?{return Ok(0);}
    let mut at=midnight_jst(&first.to_string())?+hour as i64*3600;
    if at+3600<=lo{at+=7*DAY;}
    if at>=hi{Ok(0)}else{Ok(1+(hi-1-at)/(7*DAY))}
}
fn heatmap(c:&Connection,f:&Filters,s:Option<Span>,obs:Option<Observed>)->Out<Vec<Value>>{
    let w="((CAST(strftime('%w',ts,'unixepoch','+9 hours') AS INTEGER)+6)%7)";
    let h="CAST(strftime('%H',ts,'unixepoch','+9 hours') AS INTEGER)";
    let mut items=BTreeMap::new();
    for r in records(c,&format!("SELECT {w} weekday,{h} hour,{METRICS} FROM history{} GROUP BY weekday,hour",f.sql()),&f.args)?{
        if let (Some(w),Some(h))=(r["weekday"].as_u64(),r["hour"].as_u64()){items.insert((w,h),r);}
    }
    let mut out=Vec::with_capacity(168);
    for weekday in 0..7u64{for hour in 0..24u64{
        let mut row=items.remove(&(weekday,hour)).unwrap_or_else(empty_metrics);
        row["weekday"]=json!(weekday);row["hour"]=json!(hour);let e=slots(s,obs,weekday as u32,hour as u32)?;
        row["eligibleSlots"]=json!(e);status(&mut row,e>0);flag_ratios(&mut row);out.push(row);
    }}
    if !items.is_empty(){return Err(calendar_err());}Ok(out)
}
fn calendar(c:&Connection,o:&Value,span:Option<Span>,obs:Option<Observed>)->Out<(Vec<Value>,i64,i64,i64)>{
    let limit=integer(o,"calendarLimit")?.unwrap_or(366).clamp(1,366);
    let count=span.map_or(0,Span::days);
    let offset=integer(o,"calendarOffset")?.unwrap_or((count-limit).max(0));
    if offset<0{return Err("カレンダーのページ位置が不正です。".into());}
    let Some(span)=span else{return Ok((vec![],offset,limit,count));};
    if offset>=count{return Ok((vec![],offset,limit,count));}
    let page=Span{from:plus(span.from,offset as u64)?,to:plus(span.from,(offset+limit-1).min(count-1) as u64)?};
    let mut f=bare(o)?;add_span(&mut f,page)?;
    let mut items=BTreeMap::new();
    for r in records(c,&format!("SELECT date(ts,'unixepoch','+9 hours') day,{METRICS} FROM history{} GROUP BY day",f.sql()),&f.args)?{
        if let Some(s)=r["day"].as_str(){items.insert(s.to_owned(),r);}
    }
    let mut rows=vec![];let mut d=page.from;
    while d<=page.to{
        let key=d.to_string();let mut r=items.remove(&key).unwrap_or_else(empty_metrics);r["day"]=json!(key);
        r["weekday"]=json!(d.weekday().num_days_from_monday());
        let eligible=obs.is_some_and(|ob|d>=ob.span.from&&d<=ob.span.to);
        status(&mut r,eligible);flag_ratios(&mut r);rows.push(r);
        if d==page.to{break;}d=plus(d,1)?;
    }
    if !items.is_empty(){return Err(calendar_err());}Ok((rows,offset,limit,count))
}
fn streak(c:&Connection,f:&Filters,span:Option<Span>,obs:Option<Observed>)->Out<Value>{
    let sql=format!("SELECT DISTINCT date(ts,'unixepoch','+9 hours') day FROM history{} {} ms>0 ORDER BY day",f.sql(),if f.terms.is_empty(){"WHERE"}else{"AND"});
    let mut stmt=c.prepare(&sql).map_err(err)?;let mut cursor=stmt.query(params_from_iter(&f.args)).map_err(err)?;
    let mut longest=0i64;let mut longest_from=None;let mut longest_to=None;let mut run=0i64;let mut run_from=None;let mut prev=None;
    while let Some(row)=cursor.next().map_err(err)?{
        let d=date(&row.get::<_,String>(0).map_err(err)?)?;
        if prev.is_some_and(|p:NaiveDate|d.signed_duration_since(p).num_days()==1){run+=1;}
        else{run=1;run_from=Some(d);}
        if run>longest{longest=run;longest_from=run_from;longest_to=Some(d);}
        prev=Some(d);
    }
    let anchor=span.and_then(|s|obs.and_then(|o|s.intersect(o.span))).map(|s|s.to);
    let current=anchor.map(|a|if prev==Some(a){run}else{0});
    let dt=|d:Option<NaiveDate>|d.map(|x|x.to_string());
    Ok(json!({"longestDays":longest,"longestFrom":dt(longest_from),"longestTo":dt(longest_to),
        "currentDays":current,"anchorDate":dt(anchor),"lastPositiveDate":dt(prev),"lastStreakDays":run}))
}
fn enum_label(group:&str,key:&Value)->(Value,Option<String>){
    if key.is_null(){return (json!("不明"),Some("data.listening.unknown".into()));}
    if matches!(group,"skipped"|"shuffle"|"offline"){
        return match key.as_i64(){Some(0)=>(json!("いいえ"),Some("data.listening.no".into())),Some(1)=>(json!("はい"),Some("data.listening.yes".into())),_=>(json!("不明"),Some("data.listening.unknown".into()))};
    }
    let s=key.as_str().unwrap_or("");
    if group=="media"{
        let (label,key)=match s{"music"=>("音楽","music"),"podcast"=>("ポッドキャスト","podcast"),"audiobook"=>("オーディオブック","audiobook"),"video"=>("動画","video"),_=>("不明","unknown")};
        return(json!(label),Some(format!("data.habits.media.{key}")));
    }
    let namespace=if group=="platform"{"platform"}else{"reason"};
    let allowed=if namespace=="platform"{["android","ios","windows","macos","linux","web","other"].contains(&s)}else{["trackdone","fwdbtn","backbtn","endplay","playbtn","appload","clickrow","remote","trackerror","logout","popup","unexpected-exit","unexpected-exit-while-paused","unknown","other"].contains(&s)};
    (key.clone(),allowed.then(||format!("data.listening.{namespace}.{s}")))
}
fn breakdown(c:&Connection,f:&Filters)->Out<Value>{
    let mut out=Map::new();
    for (group,col) in [("media","media"),("platform","platform"),("reasonStart","reason_start"),("reasonEnd","reason_end"),("skipped","skipped"),("shuffle","shuffle"),("offline","offline")]{
        let mut rows=records(c,&format!("SELECT {col} key,{METRICS} FROM history{} GROUP BY {col} ORDER BY events DESC,{col} LIMIT 101",f.sql()),&f.args)?;
        // Normalized enum domains are bounded; malformed overlarge legacy categories fail closed.
        if rows.len()>100{return Err("分類の数が上限を超えています。".into());}
        for row in &mut rows{
            let (label,k)=enum_label(group,&row["key"]);row["label"]=label;
            if let Some(k)=k{put_key(row,"label",&k);}
            flag_ratios(row);
        }
        out.insert(group.to_owned(),json!(rows));
    }
    Ok(Value::Object(out))
}
fn sessions(c:&Connection,f:&Filters,gap:i64,p:&Page)->Out<(Value,Vec<Value>,i64)>{
    let gap_seconds=gap*60;
    let base=format!("WITH ordered AS (
        SELECT id,ts,media,ms,lag(ts) OVER(ORDER BY ts,id) prev
        FROM history{} {} ms>0
      ), segmented AS (
        SELECT *,sum(CASE WHEN prev IS NULL OR ts-prev>{gap_seconds} THEN 1 ELSE 0 END)
        OVER(ORDER BY ts,id ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) session FROM ordered
      ), grouped AS (
        SELECT session,min(ts) startTs,max(ts) endTs,count(*) events,count(*) plays,
            count(CASE WHEN ms>=30000 THEN 1 END) plays30,sum(ms) ms,
            sum(CASE WHEN media='music' THEN ms ELSE 0 END) musicMs,
            sum(CASE WHEN media!='music' THEN ms ELSE 0 END) nonMusicMs,
            count(DISTINCT media) mediaTypes
        FROM segmented GROUP BY session
      )",f.sql(),if f.terms.is_empty(){"WHERE"}else{"AND"});
    let mut totals=records(c,&format!("{base} SELECT count(*) count,sum(events) events,sum(ms) ms,avg(ms) meanRecordedMs,max(ms) longestRecordedMs FROM grouped"),&f.args)?.remove(0);
    if totals["events"].is_null(){totals["events"]=json!(0);}
    totals["gapMinutes"]=json!(gap);
    let total=totals["count"].as_i64().unwrap_or(0);
    let rows=records(c,&format!("{base} SELECT session,startTs,endTs,datetime(startTs,'unixepoch','+9 hours') firstAt,datetime(endTs,'unixepoch','+9 hours') lastAt,(endTs-startTs) observedSpanSeconds,events,plays,plays30,ms,musicMs,nonMusicMs,mediaTypes FROM grouped ORDER BY endTs DESC,session DESC{}",p.suffix()),&f.args)?;
    Ok((totals,rows,total))
}
fn session_columns()->Vec<Value>{
    let mut c=cols(&[("firstAt","最初の記録（JST）","text"),("lastAt","最後の記録（JST）","text"),("events","履歴記録","number"),("plays30","30秒以上","number"),("ms","再生時間","duration"),("musicMs","音楽の再生時間","duration"),("nonMusicMs","音楽以外の再生時間","duration"),("mediaTypes","種類数","number")]);
    for (r,key) in c.iter_mut().zip(["data.habits.session_first","data.habits.session_last","data.listening.label.events","data.listening.label.plays30","data.listening.label.playtime","data.listening.label.music_playtime","data.habits.non_music_ms","data.habits.media_types"]){put_key(r,"label",key);}
    c
}
pub(super) fn query(c:&Connection,o:&Value)->Out<Value>{
    let _=Filters::history(o,true)?; // validate outer conditions even for empty data
    let obs=observed(c)?;let span=range(o,obs)?;let f=scoped(o,span)?;
    let gap=integer(o,"sessionGapMinutes")?.unwrap_or(30);
    if !(5..=240).contains(&gap){return Err("セッション間隔は5〜240分で指定してください。".into());}
    let summary_only=match o.get("summaryOnly"){None|Some(Value::Null)=>false,Some(v)=>v.as_bool().ok_or_else(||"summaryOnlyは真偽値で指定してください。".to_string())?};
    let p=Page::new(o)?;
    let mut t=stats(c,&f,span,obs)?;flag_ratios(&mut t);
    let summary=summary(&t);
    let mut result=json!({"view":"habits","range":span.map(Span::value),"coverage":obs.map(|o|o.span.value()),"stats":t,"summary":summary,
        "note":NOTE,"noteKey":"data.habits.note","columns":session_columns(),
        "heatmap":[],"calendar":[],"calendarOffset":0,"calendarLimit":0,"calendarTotal":0,
        "streak":null,"sessions":null,"breakdown":{},"rows":[],"total":0,"offset":p.offset,"limit":p.limit});
    if summary_only{return Ok(result);}
    let (calendar,off,limit,count)=calendar(c,o,span,obs)?;
    result["heatmap"]=json!(heatmap(c,&f,span,obs)?);result["calendar"]=json!(calendar);
    result["calendarOffset"]=json!(off);result["calendarLimit"]=json!(limit);result["calendarTotal"]=json!(count);
    result["streak"]=streak(c,&f,span,obs)?;result["breakdown"]=breakdown(c,&f)?;
    let (s,rows,total)=sessions(c,&f,gap,&p)?;result["sessions"]=s;result["rows"]=json!(rows);result["total"]=json!(total);
    Ok(result)
}
#[cfg(test)]
mod tests;
