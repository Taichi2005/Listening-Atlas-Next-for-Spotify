//! Drill into one JST date, hour, and minute using exact recorded event timestamps.
//! No audio access, catalog request, or estimation of a continuous playback interval.
use super::habits::{date_opt,empty_metrics,observed,put_key,stat_key,status,Observed,METRICS};
use super::listening::{cell,choice,cols,integer,midnight_jst,records,sval,Filters,Out,Page};
use chrono::{Datelike,NaiveDate};
use rusqlite::Connection;
use serde_json::{json,Value};
use std::collections::BTreeMap;

const NOTE:&str="主履歴（長期履歴優先、通常履歴と非加算）を日本時間の記録終了時刻で日・時間・分へ割り当てます。再生時間はその記録の既知時間の合計です。開始時刻や実際の連続再生区間を推定せず、日またぎ・時またぎ・分またぎの時間を分割しません。0ms、時間不明、記録なし、観測範囲外を区別します。観測範囲は最初と最後の主履歴記録の間であり、連続的なログ取得を保証しません。曲別の集計は正規URI一致のみ、URIがない記録は件別に表示し再生記録詳細へ移動します。";
const EVENT_SELECT:&str="id,ts,datetime(ts,'unixepoch','+9 hours') at,title,artist,album,media,uri,CASE WHEN ms>=0 THEN ms END ms,skipped,shuffle,offline,platform,reason_start,reason_end,source";
const VALID_URI:&str="(uri IS NOT NULL AND length(uri)>22 AND substr(uri,1,length(uri)-22) IN ('spotify:track:','spotify:episode:','spotify:chapter:','spotify:audiobook:') AND length(substr(uri,-22))=22 AND substr(uri,-22) NOT GLOB '*[^A-Za-z0-9]*')";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Window{lo:i64,hi:i64}
impl Window{
    fn day(day:i64)->Out<Self>{Ok(Self{lo:day,hi:day.checked_add(86400).ok_or_else(boundary)?})}
    fn hour(self,n:i64)->Self{let lo=self.lo+n*3600;Self{lo,hi:lo+3600}}
    fn minute(self,n:i64)->Self{let lo=self.lo+n*60;Self{lo,hi:lo+60}}
    fn intersects(self,obs:Option<Observed>)->bool{obs.is_some_and(|o|self.lo<=o.last&&self.hi>o.first)}
    fn partial(self,obs:Option<Observed>)->bool{obs.is_some_and(|o|self.intersects(Some(o))&&(self.lo<o.first||self.hi>o.last.saturating_add(1)))}
    fn value(self)->Out<Value>{Ok(json!({"fromAt":jst(self.lo)?,"toAtExclusive":jst(self.hi)?,"fromTs":self.lo,"toTsExclusive":self.hi}))}
}
fn boundary()->String{"日内の暦境界を計算できません。".into()}
fn jst(ts:i64)->Out<String>{
    let shifted=ts.checked_add(32400).ok_or_else(boundary)?;
    let d=chrono::DateTime::from_timestamp(shifted,0).ok_or_else(boundary)?;
    if !(1..=9999).contains(&d.year()){return Err(boundary());}
    Ok(d.format("%Y-%m-%d %H:%M:%S").to_string())
}
fn valid_uri(v:&str)->bool{
    let mut p=v.split(':');
    p.next()==Some("spotify") && matches!(p.next(),Some("track"|"episode"|"chapter"|"audiobook")) &&
        p.next().is_some_and(|id|id.len()==22&&id.bytes().all(|b|b.is_ascii_alphanumeric())) && p.next().is_none()
}
fn parse_day(o:&Value)->Out<(String,NaiveDate,Window)>{
    let s=sval(o,"day")?.ok_or_else(||"日内明細の日付を指定してください。".to_owned())?;
    let ts=midnight_jst(&s)?;
    let d=NaiveDate::parse_from_str(&s,"%Y-%m-%d").map_err(|_|boundary())?;
    let day=Window::day(ts)?;
    // Reject an exclusive endpoint outside the representable strict JST string domain.
    day.value()?;
    for (a,b) in [("from","to"),("rangeFrom","rangeTo")]{
        let lo=date_opt(o,a)?;let hi=date_opt(o,b)?;
        if matches!((lo,hi),(Some(a),Some(b)) if a>b){return Err("開始日は終了日以前にしてください。".into());}
        if lo.is_some_and(|s|d<s)||hi.is_some_and(|s|d>s){return Err("選択日は現在の表示範囲外です。".into());}
    }
    Ok((s,d,day))
}
fn outer_options(o:&Value)->Value{
    let mut o=o.clone();
    // The day/hour/minute parameters define the instant range. Preserve outer calendar
    // filters and media/search/URI, never an accidental prior drill-down's instant filters.
    if let Some(m)=o.as_object_mut(){m.remove("fromAt");m.remove("toAtExclusive");}
    o
}
fn filtered(o:&Value,w:Window)->Out<Filters>{
    let mut f=Filters::history(o,true)?;
    let lo=f.arg(w.lo);let hi=f.arg(w.hi);
    f.terms.push(format!("ts>={lo}"));f.terms.push(format!("ts<{hi}"));
    Ok(f)
}
fn stats(c:&Connection,o:&Value,w:Window,obs:Option<Observed>)->Out<Value>{
    let f=filtered(o,w)?;
    let sql=format!("SELECT {METRICS},datetime(min(ts),'unixepoch','+9 hours') firstAt,datetime(max(ts),'unixepoch','+9 hours') lastAt,min(source) source FROM history{}",f.sql());
    let mut r=records(c,&sql,&f.args)?.remove(0);
    status(&mut r,w.intersects(obs));r["partialCoverage"]=json!(w.partial(obs));Ok(r)
}
fn buckets(c:&Connection,o:&Value,w:Window,obs:Option<Observed>,hourly:bool,hour:Option<i64>)->Out<Vec<Value>>{
    let f=filtered(o,w)?;
    let expr=if hourly{"CAST(strftime('%H',ts,'unixepoch','+9 hours') AS INTEGER)"}else{"CAST(strftime('%M',ts,'unixepoch','+9 hours') AS INTEGER)"};
    let rows=records(c,&format!("SELECT {expr} bucket,{METRICS} FROM history{} GROUP BY bucket",f.sql()),&f.args)?;
    let mut items=BTreeMap::new();
    for r in rows{
        if let Some(n)=r["bucket"].as_i64(){items.insert(n,r);}
    }
    let max=if hourly{24}else{60};let mut result=Vec::with_capacity(max as usize);
    for n in 0..max{
        let mut row=items.remove(&n).unwrap_or_else(empty_metrics);
        if let Some(m)=row.as_object_mut(){m.remove("bucket");}
        let sub=if hourly{w.hour(n)}else{w.minute(n)};
        row["key"]=json!(if hourly{format!("{n:02}:00")}else{format!("{:02}:{n:02}",hour.unwrap_or(0))});
        row["hour"]=json!(if hourly{n}else{hour.unwrap_or(0)});
        if !hourly{row["minute"]=json!(n);}
        let bound=sub.value()?;
        row["fromAt"]=bound["fromAt"].clone();row["toAtExclusive"]=bound["toAtExclusive"].clone();
        row["fromTs"]=bound["fromTs"].clone();row["toTsExclusive"]=bound["toTsExclusive"].clone();
        status(&mut row,sub.intersects(obs));row["partialCoverage"]=json!(sub.partial(obs));result.push(row);
    }
    if !items.is_empty(){return Err(boundary());}
    Ok(result)
}
fn summary(t:&Value)->Vec<Value>{
    vec![
        stat_key("再生時間","data.listening.label.playtime",t["ms"].clone(),"ms"),
        stat_key("再生（0ms超）","data.listening.label.plays_positive",t["plays"].clone(),"回"),
        stat_key("30秒以上","data.listening.label.plays30",t["plays30"].clone(),"回"),
        stat_key("履歴記録","data.listening.label.events",t["events"].clone(),"件"),
        stat_key("0msの記録","data.listening.label.zero_records",t["zero"].clone(),"件"),
        stat_key("時間不明","data.listening.label.unknown_duration",t["missing"].clone(),"件"),
        stat_key("初回記録","data.listening.label.first_record",t["firstAt"].clone(),""),
        stat_key("直近記録","data.listening.label.last_record",t["lastAt"].clone(),""),
    ]
}
fn detail_opts(day:&str,w:Window,outer:&Value,uri:&str,event:Option<i64>)->Out<Value>{
    let mut v=json!({"uri":uri,"from":day,"to":day,"fromAt":jst(w.lo)?,"toAtExclusive":jst(w.hi)?});
    if let Some(id)=event{v["eventId"]=json!(id);}
    if let Some(media)=outer["media"].as_str().filter(|s|*s!="all"){v["media"]=json!(media);}
    // The outer search is frozen into the selected detail scope. Its own q remains a table search.
    if let Some(q)=outer["q"].as_str().filter(|s|!s.trim().is_empty()){v["scopeQ"]=json!(q);}
    Ok(v)
}
fn record_link(id:i64)->Value{json!({"view":"play_detail","opts":{"id":id}})}
fn uri_link(day:&str,w:Window,o:&Value,uri:&str,event:Option<i64>)->Out<Value>{Ok(json!({"view":"track_detail","opts":detail_opts(day,w,o,uri,event)?}))}
fn event_links(row:&mut Value,day:&str,w:Window,o:&Value)->Out<()>{
    let id=row["id"].as_i64().filter(|id|*id>0).ok_or_else(||"履歴番号が不正です。".to_string())?;
    let record=record_link(id);
    let uri=row["uri"].as_str().filter(|s|valid_uri(s)).map(str::to_owned);
    row["recordKey"]=record.clone();
    if let Some(uri)=uri{
        let link=uri_link(day,w,o,&uri,Some(id))?;
        row["identity"]=json!("uri");row["detailKey"]=link.clone();row["links"]=json!({"track":link});
        if row["media"]=="music"&&uri.starts_with("spotify:track:"){row["artworkKey"]=json!({"track":uri});}
    }else{
        row["identity"]=json!("event");row["detailKey"]=record;
        // A URI-less row must never be linked to a guessed track identity or name grouping.
    }
    Ok(())
}
fn enum_labels(row:&mut Value){
    for(field,kind)in [("platform","platform"),("reason_start","reason"),("reason_end","reason")]{
        let Some(s)=row[field].as_str()else{continue;};
        let allowed=if kind=="platform"{["android","ios","windows","macos","linux","web","other"].contains(&s)}
        else{["trackdone","fwdbtn","backbtn","endplay","playbtn","appload","clickrow","remote","trackerror","logout","popup","unexpected-exit","unexpected-exit-while-paused","unknown","other"].contains(&s)};
        if allowed{let key=format!("data.listening.{kind}.{s}");put_key(row,field,&key);}
    }
}
fn event_page(c:&Connection,o:&Value,w:Window,day:&str,p:&Page)->Out<(Vec<Value>,i64)>{
    let f=filtered(o,w)?;
    let order=match choice(o,"sort",&["oldest","newest","longest"],"oldest")?{
        "newest"=>"ts DESC,id DESC",
        "longest"=>"(ms IS NULL OR ms<0),ms DESC,ts ASC,id ASC",
        _=>"ts ASC,id ASC"
    };
    let total=cell(c,&format!("SELECT count(*) FROM history{}",f.sql()),&f.args)?;
    let mut rows=records(c,&format!("SELECT {EVENT_SELECT} FROM history{} ORDER BY {order}{}",f.sql(),p.suffix()),&f.args)?;
    for row in &mut rows{event_links(row,day,w,o)?;enum_labels(row);}
    Ok((rows,total))
}
fn track_page(c:&Connection,o:&Value,w:Window,day:&str,offset:i64,limit:i64,sort:&str,count:bool)->Out<(Vec<Value>,Option<i64>)>{
    let f=filtered(o,w)?;
    let entity=format!("CASE WHEN {VALID_URI} THEN 'uri|'||uri ELSE 'event|'||id END");
    let base=format!("WITH identified AS MATERIALIZED (
      SELECT *,{entity} entity FROM history{}
    ), grouped AS (
      SELECT entity,{METRICS},min(ts) firstTs,max(ts) lastTs
      FROM identified GROUP BY entity
    )",f.sql());
    let order=match sort{
        "plays"=>"plays DESC,ms DESC,firstTs ASC,entity ASC",
        "oldest"=>"firstTs ASC,entity ASC",
        "newest"=>"lastTs DESC,entity ASC",
        _=>"(ms IS NULL),ms DESC,plays DESC,firstTs ASC,entity ASC"
    };
    let outer_order=match sort{
        "plays"=>"p.plays DESC,p.ms DESC,p.firstTs ASC,p.entity ASC",
        "oldest"=>"p.firstTs ASC,p.entity ASC",
        "newest"=>"p.lastTs DESC,p.entity ASC",
        _=>"(p.ms IS NULL),p.ms DESC,p.plays DESC,p.firstTs ASC,p.entity ASC"
    };
    let total=if count{Some(cell(c,&format!("{base} SELECT count(*) FROM grouped"),&f.args)?)}else{None};
    // The selected group page alone needs a representative; use one real row rather
    // than independently selecting artist/title/album, which could mix metadata.
    let sql=format!("{base}, paged AS MATERIALIZED (
       SELECT * FROM grouped ORDER BY {order} LIMIT {limit} OFFSET {offset}
    ), reps AS (
       SELECT i.*,row_number() OVER(PARTITION BY i.entity ORDER BY
         (nullif(i.title,'') IS NOT NULL)+(nullif(i.artist,'') IS NOT NULL)+(nullif(i.album,'') IS NOT NULL) DESC,
         i.ts DESC,i.id DESC) choice
       FROM identified i JOIN paged p ON p.entity=i.entity
    ) SELECT p.*,datetime(firstTs,'unixepoch','+9 hours') firstAt,
        datetime(lastTs,'unixepoch','+9 hours') lastAt,r.id representativeId,r.title,r.artist,r.album,r.uri,r.media
      FROM paged p JOIN reps r ON r.entity=p.entity AND r.choice=1
      ORDER BY {outer_order}");
    let mut rows=records(c,&sql,&f.args)?;
    for row in &mut rows{
        let id=row["representativeId"].as_i64().filter(|n|*n>0).ok_or_else(||"履歴番号が不正です。".to_string())?;
        let uri=row["uri"].as_str().filter(|s|valid_uri(s)).map(str::to_owned);
        if let Some(uri)=uri{
            let link=uri_link(day,w,o,&uri,None)?;
            row["identity"]=json!("uri");row["identityLabel"]=json!("正規URI一致");put_key(row,"identityLabel","data.day_detail.identity.uri");
            row["detailKey"]=link.clone();row["links"]=json!({"track":link});
            if row["media"]=="music"&&uri.starts_with("spotify:track:"){row["artworkKey"]=json!({"track":uri});}
        }else{
            let link=record_link(id);
            row["identity"]=json!("event");row["identityLabel"]=json!("記録単位（URIなし・不明）");put_key(row,"identityLabel","data.day_detail.identity.event");
            row["detailKey"]=link.clone();row["recordKey"]=link;
        }
        status(row,true);
    }
    Ok((rows,total))
}
fn columns()->Vec<Value>{
    let mut c=cols(&[("at","記録日時（JST）","text"),("title","タイトル","text"),("artist","名義","text"),("album","アルバム","text"),("ms","記録時間","duration"),("media","種類","media"),("skipped","スキップ","boolean"),("shuffle","シャッフル","boolean"),("offline","オフライン","boolean"),("platform","環境","text"),("reason_start","開始理由","text"),("reason_end","終了理由","text")]);
    for(r,key)in c.iter_mut().zip(["data.listening.label.record_jst","data.listening.label.title","data.listening.label.artist","data.listening.label.album","data.listening.label.recorded_time","data.listening.label.media","data.listening.label.skipped","data.listening.label.shuffle","data.listening.label.offline","data.listening.label.platform","data.listening.label.reason_start","data.listening.label.reason_end"]){put_key(r,"label",key);}
    c
}
fn track_columns()->Vec<Value>{
    let mut c=cols(&[("title","タイトル","text"),("artist","名義","text"),("album","アルバム","text"),("identityLabel","識別根拠","text"),("ms","再生時間","duration"),("plays","再生","number"),("plays30","30秒以上","number"),("events","履歴記録","number"),("firstAt","初回記録","text"),("lastAt","直近記録","text")]);
    for(r,key)in c.iter_mut().zip(["data.listening.label.title","data.listening.label.artist","data.listening.label.album","data.day_detail.identity_label","data.listening.label.playtime","data.listening.label.plays","data.listening.label.plays30","data.listening.label.events","data.listening.label.first_record","data.listening.label.last_record"]){put_key(r,"label",key);}
    c
}
pub(super) fn query(c:&Connection,o:&Value)->Out<Value>{
    if !o.is_object(){return Err("条件はオブジェクトで指定してください。".into());}
    let (day,_date,daily)=parse_day(o)?;
    let hour=integer(o,"hour")?;let minute=integer(o,"minute")?;
    if hour.is_some_and(|n|!(0..24).contains(&n)){return Err("時間帯は0〜23時で指定してください。".into());}
    if minute.is_some_and(|n|!(0..60).contains(&n)) || minute.is_some()&&hour.is_none(){return Err("分は時間帯を選択して0〜59分で指定してください。".into());}
    let hour_window=hour.map(|n|daily.hour(n));
    let selected=hour_window.map_or(daily,|w|minute.map_or(w,|m|w.minute(m)));
    let selection=selected.value()?;
    let outer=outer_options(o);
    let obs=observed(c)?;
    let p=Page::new(o)?;
    let track_offset=integer(o,"trackOffset")?.unwrap_or(0);
    if track_offset<0{return Err("曲一覧のページ位置が不正です。".into());}
    let track_limit=integer(o,"trackLimit")?.unwrap_or(40).clamp(1,200);
    let track_sort=choice(o,"trackSort",&["time","plays","oldest","newest"],"time")?;
    let day_stats=stats(c,&outer,daily,obs)?;
    let selected_stats=if selected==daily{day_stats.clone()}else{stats(c,&outer,selected,obs)?};
    let hours=buckets(c,&outer,daily,obs,true,None)?;
    let minutes=if let Some(w)=hour_window{buckets(c,&outer,w,obs,false,hour)?}else{vec![]};
    let (rows,total)=event_page(c,&outer,selected,&day,&p)?;
    let (tracks,track_total)=track_page(c,&outer,selected,&day,track_offset,track_limit,track_sort,true)?;
    let top_tracks=if track_sort=="time"&&track_offset==0&&track_limit>=10{tracks.iter().take(10).cloned().collect::<Vec<_>>() }
        else{track_page(c,&outer,selected,&day,0,10,"time",false)?.0};
    let coverage_time=if let Some(obs)=obs{Some(json!({"firstAt":jst(obs.first)?,"lastAt":jst(obs.last)?}))}else{None};
    let summary=summary(&selected_stats);
    Ok(json!({
        "view":"day_detail","day":day,"hour":hour,"minute":minute,"coverage":obs.map(|o|o.span.value()),"coverageTime":coverage_time,
        "range":{"from":day,"to":day},"selection":selection,"stats":selected_stats,"dayStats":day_stats,"summary":summary,
        "hours":hours,"minutes":minutes,"rows":rows,"total":total,"offset":p.offset,"limit":p.limit,"columns":columns(),
        "tracks":tracks,"topTracks":top_tracks,"trackTotal":track_total.unwrap_or(0),"trackOffset":track_offset,"trackLimit":track_limit,
        "trackSort":track_sort,"trackColumns":track_columns(),"note":NOTE,"noteKey":"data.day_detail.note"}))
}
#[cfg(test)]
mod tests;
