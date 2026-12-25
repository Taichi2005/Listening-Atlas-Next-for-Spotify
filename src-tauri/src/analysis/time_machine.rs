//! Exact recorded-period comparison; no official Wrapped/global-popularity inference.
use super::habits::{bare,calendar_err,covered_days,date_opt,empty_metrics,minus,observed,plus,put_key,scoped,stat_key,stats,status,Observed,Span,ALBUM_KEY,ARTIST_KEY,METRICS,TRACK_KEY,TRACK_VALID};
use super::listening::{choice,cols,records,sval,Filters,Out,Page};
use chrono::{Datelike,NaiveDate,Weekday};
use rusqlite::Connection;
use serde_json::{json,Map,Value};
use std::collections::BTreeMap;

const NOTE:&str="A期間と比較元B期間を別々に集計します。日本時間の記録終了日時、長期履歴優先、通常履歴を加算しません。前年同週はISO週（月曜始まり）で、最終観測日または指定日までと対応曜日までを比較します。前年に第53週がない場合だけ第52週を使います。順位は選択指標の正の値・同値同順位（次順位は飛びます）。新登場・圏外は片方の期間の順位がないことだけを示し、初聴・全履歴での未聴を保証しません。比較元の記録がない場合は照合保留。欠測を0にせず既知時間のみを合計します。検索は順位を変えず表示グループを絞ります。名称一致は同一録音・名義ID・盤IDを保証しません。";
const MAX_BINS:usize=1200;
#[derive(Clone,Copy,Debug)]
struct Periods{a:Span,b:Span,anchor:NaiveDate,preset:&'static str,adjusted:bool}
fn pair(o:&Value,a:&str,b:&str)->Out<Option<Span>>{
    match(date_opt(o,a)?,date_opt(o,b)?){
        (None,None)=>Ok(None),
        (Some(from),Some(to)) if from<=to=>Ok(Some(Span{from,to})),
        (Some(_),Some(_))=>Err("開始日は終了日以前にしてください。".into()),
        _=>Err("比較期間の開始日と終了日を両方指定してください。".into())
    }
}
fn periods(o:&Value,obs:Option<Observed>)->Out<Option<Periods>>{
    let a_exp=pair(o,"from","to")?;
    let b_exp=pair(o,"compareFrom","compareTo")?;
    let default=if b_exp.is_some(){"custom"}else if a_exp.is_some(){"previous_period"}else{"last_year_week"};
    let preset=choice(o,"preset",&["last_year_week","previous_period","custom"],default)?;
    let explicit_anchor=date_opt(o,"anchorDate")?;
    if preset=="custom"{
        let a=a_exp.ok_or_else(||"比較期間Aの開始日と終了日が必要です。".to_string())?;
        let b=b_exp.ok_or_else(||"比較期間Bの開始日と終了日が必要です。".to_string())?;
        return Ok(Some(Periods{a,b,anchor:explicit_anchor.unwrap_or(a.to),preset:"custom",adjusted:false}));
    }
    let Some(anchor)=explicit_anchor.or_else(||a_exp.map(|s|s.to)).or_else(||obs.map(|x|x.span.to))else{return Ok(None);};
    if preset=="previous_period"{
        let a=if let Some(a)=a_exp{a}else{Span{from:minus(anchor,6)?,to:anchor}};
        let b_end=minus(a.from,1)?;let b_start=minus(a.from,a.days() as u64)?;
        let b=Span{from:b_start,to:b_end};b.bounds()?;
        return Ok(Some(Periods{a,b,anchor,preset:"previous_period",adjusted:false}));
    }
    let week=anchor.iso_week();let weekday=anchor.weekday().num_days_from_monday() as u64;
    let from=minus(anchor,weekday)?;
    let year=week.year()-1;if year<1{return Err(calendar_err());}
    let prior=NaiveDate::from_isoywd_opt(year,week.week(),Weekday::Mon);
    let adjusted=prior.is_none();
    let b_from=prior.or_else(||NaiveDate::from_isoywd_opt(year,52,Weekday::Mon)).ok_or_else(calendar_err)?;
    let a=Span{from,to:anchor};let b=Span{from:b_from,to:plus(b_from,weekday)?};a.bounds()?;b.bounds()?;
    Ok(Some(Periods{a,b,anchor,preset:"last_year_week",adjusted}))
}
fn period(c:&Connection,o:&Value,s:Span,obs:Option<Observed>)->Out<Value>{
    let f=scoped(o,Some(s))?;let t=stats(c,&f,Some(s),obs)?;
    let covered=covered_days(s,obs);
    let coverage=if covered==0{"outside"}else if covered<s.days(){"partial"}else{"covered"};
    let label=match coverage{"outside"=>"観測範囲外","partial"=>"一部観測範囲内",_=>"観測範囲内"};
    let mut r=json!({"from":s.from.to_string(),"to":s.to.to_string(),"coverageStatus":coverage,"coverageLabel":label,"calendarDays":s.days(),"coveredDays":covered,"stats":t});
    put_key(&mut r,"coverageLabel",&format!("data.time_machine.coverage.{coverage}"));Ok(r)
}
fn comparable(p:&Value)->bool{
    p["coveredDays"].as_i64().unwrap_or(0)>0 && p["stats"]["events"].as_i64().unwrap_or(0)>0 && !p["stats"]["ms"].is_null()
}
fn month_start(d:NaiveDate)->Out<NaiveDate>{d.with_day(1).ok_or_else(calendar_err)}
fn next_month(d:NaiveDate)->Out<NaiveDate>{
    let (year,month)=if d.month()==12{(d.year()+1,1)}else{(d.year(),d.month()+1)};
    NaiveDate::from_ymd_opt(year,month,1).ok_or_else(calendar_err)
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Grain{Week,Month}
impl Grain{
    fn pick(raw:&str,p:Periods)->Self{match raw{"week"=>Self::Week,"month"=>Self::Month,_ if p.a.days().max(p.b.days())<=126=>Self::Week,_=>Self::Month}}
    fn name(self)->&'static str{if self==Self::Week{"week"}else{"month"}}
    fn expr(self)->&'static str{if self==Self::Week{"date(ts,'unixepoch','+9 hours',printf('-%d days',(cast(strftime('%w',ts,'unixepoch','+9 hours') AS integer)+6)%7))"}else{"strftime('%Y-%m',ts,'unixepoch','+9 hours')"}}
    fn floor(self,d:NaiveDate)->Out<NaiveDate>{if self==Self::Week{minus(d,d.weekday().num_days_from_monday() as u64)}else{month_start(d)}}
    fn next(self,d:NaiveDate)->Out<NaiveDate>{if self==Self::Week{plus(d,7)}else{next_month(d)}}
    fn key(self,d:NaiveDate)->String{if self==Self::Week{d.to_string()}else{format!("{:04}-{:02}",d.year(),d.month())}}
}
fn calendar(span:Span,g:Grain)->Out<Vec<(String,Span)>>{
    let mut d=g.floor(span.from)?;let mut rows=vec![];
    while d<=span.to{
        if rows.len()>=MAX_BINS{return Err("比較グラフの期間が長すぎます。期間を絞るか月別にしてください。".into());}
        let next=g.next(d)?;rows.push((g.key(d),Span{from:d.max(span.from),to:minus(next,1)?.min(span.to)}));d=next;
    }
    Ok(rows)
}
fn trend(c:&Connection,o:&Value,s:Span,g:Grain,obs:Option<Observed>)->Out<Vec<Value>>{
    let bins=calendar(s,g)?;let f=scoped(o,Some(s))?;
    let mut m=BTreeMap::new();
    for r in records(c,&format!("SELECT {} key,{METRICS} FROM history{} GROUP BY key",g.expr(),f.sql()),&f.args)?{
        if let Some(k)=r["key"].as_str(){m.insert(k.to_owned(),r);}
    }
    let mut rows=Vec::with_capacity(bins.len());
    for (key,span) in bins{
        let mut r=m.remove(&key).unwrap_or_else(empty_metrics);
        r["key"]=json!(key);r["from"]=json!(span.from.to_string());r["to"]=json!(span.to.to_string());
        let d=covered_days(span,obs);r["coveredDays"]=json!(d);r["calendarDays"]=json!(span.days());status(&mut r,d>0);rows.push(r);
    }
    if !m.is_empty(){return Err(calendar_err());}Ok(rows)
}
fn uri(s:&str)->bool{
    let mut p=s.split(':');p.next()==Some("spotify")&&matches!(p.next(),Some("track"|"episode"|"chapter"|"audiobook"))&&p.next().is_some_and(|s|s.len()==22&&s.bytes().all(|b|b.is_ascii_alphanumeric()))&&p.next().is_none()
}
fn known(v:&Value)->Option<&str>{v.as_str().filter(|s|!s.trim().is_empty()&&s.len()<=2048&&!s.chars().any(char::is_control))}
fn links(row:&mut Value,group:&str){
    let (m,a,b,title,id)=(known(&row["media"]),known(&row["artist"]),known(&row["album"]),known(&row["title"]),known(&row["uri"]));
    let mut map=Map::new();
    if let (Some(m),Some(a))=(m,a){
        map.insert("artist".into(),json!({"view":"artist_detail","opts":{"media":m,"artist":a}}));
        if let Some(b)=b{map.insert("album".into(),json!({"view":"album_detail","opts":{"media":m,"artist":a,"album":b}}));}
    }
    if group=="track"{
        let t=if let Some(id)=id.filter(|id|uri(id)){Some(json!({"view":"track_detail","opts":{"uri":id}}))}
        else if id.is_none()&&m.is_some()&&title.is_some()&&(a.is_some()||b.is_some()){
            Some(json!({"view":"track_detail","opts":{"media":m,"title":title,"artist":a,"album":b}}))
        }else{None};
        if let Some(t)=t{map.insert("track".into(),t);}
    }
    if let Some(t)=map.get(group){row["detailKey"]=t.clone();}
    if !map.is_empty(){row["links"]=Value::Object(map);}
    if row["media"]=="music"{if let Some(id)=row["uri"].as_str().filter(|s|uri(s)&&s.starts_with("spotify:track:")){row["artworkKey"]=json!({"track":id});}}
}
fn rank_base(o:&Value,p:Periods,group:&str,metric:&str,search:Option<String>)->Out<(String,Vec<rusqlite::types::Value>)>{
    let mut common=bare(o)?;let (alo,ahi)=p.a.bounds()?;let (blo,bhi)=p.b.bounds()?;
    let lo_a=common.arg(alo);let hi_a=common.arg(ahi);let lo_b=common.arg(blo);let hi_b=common.arg(bhi);
    let where_=common.sql();let sep=if common.terms.is_empty(){"WHERE"}else{"AND"};
    let (identity,valid)=match group{"artist"=>(ARTIST_KEY,"nullif(artist,'') IS NOT NULL"),"album"=>(ALBUM_KEY,"nullif(album,'') IS NOT NULL"),_=>(TRACK_KEY,TRACK_VALID)};
    let score=match metric{"plays"=>"plays","plays30"=>"plays30",_=>"ms"};
    let search_cte=if let Some(q)=search{
        let pos=common.arg(q);
        format!(", matched AS (SELECT DISTINCT entity FROM identified WHERE instr(lower(coalesce(title,'')),lower({pos}))>0 OR instr(lower(coalesce(artist,'')),lower({pos}))>0 OR instr(lower(coalesce(album,'')),lower({pos}))>0 OR instr(lower(coalesce(uri,'')),lower({pos}))>0), filtered AS (SELECT m.* FROM merged m JOIN matched USING(entity))")
    }else{", filtered AS (SELECT * FROM merged)".to_owned()};
    let sql=format!("WITH base AS (
       SELECT 0 period,id,ts,ms,media,uri,title,artist,album FROM history{where_} {sep} ms>0 AND ts>={lo_a} AND ts<{hi_a} AND {valid}
       UNION ALL SELECT 1 period,id,ts,ms,media,uri,title,artist,album FROM history{where_} {sep} ms>0 AND ts>={lo_b} AND ts<{hi_b} AND {valid}
     ), identified AS MATERIALIZED (SELECT *,{identity} entity FROM base),
     agg AS MATERIALIZED (
       SELECT period,entity,sum(ms) ms,count(*) plays,count(CASE WHEN ms>=30000 THEN 1 END) plays30,
           count(DISTINCT date(ts,'unixepoch','+9 hours')) days
       FROM identified GROUP BY period,entity
     ), scored AS (SELECT *,{score} score FROM agg WHERE {score}>0),
     ranked AS MATERIALIZED (SELECT *,rank() OVER(PARTITION BY period ORDER BY score DESC) ranking,
       count(*) OVER(PARTITION BY period,score) ties FROM scored),
     keys AS (SELECT DISTINCT entity FROM ranked),
     merged AS (SELECT k.entity,ra.ranking rankA,rb.ranking rankB,ra.ties tiesA,rb.ties tiesB,
       aa.ms msA,bb.ms msB,coalesce(aa.plays,0) playsA,coalesce(bb.plays,0) playsB,
       coalesce(aa.plays30,0) plays30A,coalesce(bb.plays30,0) plays30B,
       coalesce(aa.days,0) daysA,coalesce(bb.days,0) daysB
       FROM keys k
       LEFT JOIN ranked ra ON ra.entity=k.entity AND ra.period=0
       LEFT JOIN ranked rb ON rb.entity=k.entity AND rb.period=1
       LEFT JOIN agg aa ON aa.entity=k.entity AND aa.period=0
       LEFT JOIN agg bb ON bb.entity=k.entity AND bb.period=1
     ){search_cte}");
    Ok((sql,common.args))
}
fn comparison_rows(c:&Connection,o:&Value,p:Periods,group:&str,metric:&str,page:&Page,search:Option<String>,known_a:bool,known_b:bool)->Out<(Vec<Value>,i64,Value)>{
    let (base,args)=rank_base(o,p,group,metric,search)?;
    let totals=records(c,&format!("{base} SELECT count(*) total,count(CASE WHEN rankA IS NOT NULL AND rankB IS NOT NULL THEN 1 END) both,count(CASE WHEN rankA IS NOT NULL AND rankB IS NULL THEN 1 END) onlyA,count(CASE WHEN rankA IS NULL AND rankB IS NOT NULL THEN 1 END) onlyB FROM filtered"),&args)?.remove(0);
    let total=totals["total"].as_i64().unwrap_or(0);
    let only_a=totals["onlyA"].as_i64().unwrap_or(0);let only_b=totals["onlyB"].as_i64().unwrap_or(0);
    let unobserved=(if known_a{0}else{only_b})+(if known_b{0}else{only_a});
    let changes=json!({"continued":totals["both"],"new":if known_b{only_a}else{0},"out":if known_a{only_b}else{0},"unobserved":unobserved});
    let fields=match group{
        "artist"=>"r.artist title,r.artist artist,NULL album,NULL uri,r.media media",
        "album"=>"r.album title,r.artist artist,r.album album,NULL uri,r.media media",
        _=>"r.title title,r.artist artist,r.album album,r.uri uri,r.media media"
    };
    // A representative is always one actual input row, never independent MIN(title/artist/album).
    // Metadata is drawn only for the requested page of groups.
    let sql=format!("{base},
      paged AS MATERIALIZED (SELECT * FROM filtered ORDER BY rankA IS NULL,rankA,rankB IS NULL,rankB,entity{}),
      reps AS (SELECT i.*,row_number() OVER(PARTITION BY i.entity ORDER BY i.period,
        (nullif(i.title,'') IS NOT NULL)+(nullif(i.artist,'') IS NOT NULL)+(nullif(i.album,'') IS NOT NULL) DESC,
        i.ts DESC,i.id DESC) choice FROM identified i JOIN paged p ON p.entity=i.entity)
      SELECT p.*,{fields} FROM paged p JOIN reps r ON r.entity=p.entity AND r.choice=1
      ORDER BY p.rankA IS NULL,p.rankA,p.rankB IS NULL,p.rankB,p.entity",page.suffix());
    let mut rows=records(c,&sql,&args)?;
    for r in &mut rows{
        let a=r["rankA"].as_i64();let b=r["rankB"].as_i64();
        let status=match(a,b){(Some(_),Some(_))=>"continued",(Some(_),None)if known_b=>"new",(None,Some(_))if known_a=>"out",_=>"unobserved"};
        let label=match status{"continued"=>"継続","new"=>"A期間のみ順位あり","out"=>"B期間のみ順位あり",_=>"照合保留"};
        r["status"]=json!(status);r["statusLabel"]=json!(label);put_key(r,"statusLabel",&format!("data.time_machine.status.{status}"));
        r["rankChange"]=json!(a.zip(b).map(|(a,b)|b-a));
        if a.is_none()&&!known_a{for k in ["playsA","plays30A","daysA"]{r[k]=Value::Null;}}
        if b.is_none()&&!known_b{for k in ["playsB","plays30B","daysB"]{r[k]=Value::Null;}}
        r["msChange"]=json!(r["msA"].as_i64().zip(r["msB"].as_i64()).map(|(a,b)|a-b));
        r["playsChange"]=json!(r["playsA"].as_i64().zip(r["playsB"].as_i64()).map(|(a,b)|a-b));
        links(r,group);
    }
    Ok((rows,total,changes))
}
fn columns()->Vec<Value>{
    let mut c=cols(&[("title","タイトル","text"),("artist","名義","text"),("rankA","A順位","number"),("rankB","B順位","number"),("rankChange","順位差（B−A）","number"),("statusLabel","比較状態","text"),("msA","A再生時間","duration"),("msB","B再生時間","duration"),("playsA","A再生","number"),("playsB","B再生","number"),("plays30A","A 30秒以上","number"),("plays30B","B 30秒以上","number")]);
    for (r,key) in c.iter_mut().zip(["data.listening.label.title","data.listening.label.artist","data.time_machine.rank_a","data.time_machine.rank_b","data.time_machine.rank_change","data.time_machine.status_label","data.time_machine.ms_a","data.time_machine.ms_b","data.time_machine.plays_a","data.time_machine.plays_b","data.time_machine.plays30_a","data.time_machine.plays30_b"]){put_key(r,"label",key);}
    c
}
fn delta(a:&Value,b:&Value,known_a:bool,known_b:bool)->Value{
    let mut d=Map::new();
    for k in ["ms","plays","plays30","days","events"]{
        let x=if known_a&&known_b{a[k].as_i64().zip(b[k].as_i64()).map(|(a,b)|a-b)}else{None};
        d.insert(k.to_string(),json!(x));
    }
    for k in ["msPerCalendarDay","msPerCoveredDay","msPerActiveDay"]{
        d.insert(k.to_string(),json!(a[k].as_f64().zip(b[k].as_f64()).map(|(a,b)|a-b)));
    }
    Value::Object(d)
}
fn summary(a:&Value,b:&Value,d:&Value)->Vec<Value>{
    vec![stat_key("A再生時間","data.time_machine.ms_a",a["ms"].clone(),"ms"),stat_key("B再生時間","data.time_machine.ms_b",b["ms"].clone(),"ms"),
        stat_key("時間差（A−B）","data.time_machine.ms_delta",d["ms"].clone(),"ms"),
        stat_key("A再生","data.time_machine.plays_a",a["plays"].clone(),"回"),stat_key("B再生","data.time_machine.plays_b",b["plays"].clone(),"回"),
        stat_key("A 30秒以上","data.time_machine.plays30_a",a["plays30"].clone(),"回"),stat_key("B 30秒以上","data.time_machine.plays30_b",b["plays30"].clone(),"回")]
}
pub(super) fn query(c:&Connection,o:&Value)->Out<Value>{
    let _=Filters::history(o,true)?;
    let group=choice(o,"group",&["track","artist","album"],"track")?;
    let metric=choice(o,"metric",&["time","plays","plays30"],"time")?;
    let raw_grain=choice(o,"grain",&["auto","week","month"],"auto")?;
    let search=sval(o,"q")?;
    let page=Page::new(o)?;
    let obs=observed(c)?;
    let mut shared=if o.is_object(){o.clone()}else{json!({})};
    if let Some(m)=shared.as_object_mut(){m.remove("q");}
    let mut result=json!({"view":"time_machine","coverage":obs.map(|o|o.span.value()),"periodA":null,"periodB":null,"anchorDate":null,"preset":o["preset"],"alignmentAdjusted":false,"overlapDays":0,
        "group":group,"metric":metric,"grain":"month","trendA":[],"trendB":[],"summary":[],"rows":[],"total":0,"offset":page.offset,"limit":page.limit,"columns":columns(),"delta":{},"changes":{"continued":0,"new":0,"out":0,"unobserved":0},"note":NOTE,"noteKey":"data.time_machine.note"});
    let Some(p)=periods(o,obs)?else{return Ok(result);};
    let grain=Grain::pick(raw_grain,p);
    calendar(p.a,grain)?;calendar(p.b,grain)?;
    let a=period(c,&shared,p.a,obs)?;let b=period(c,&shared,p.b,obs)?;
    let known_a=comparable(&a);let known_b=comparable(&b);
    let (rows,total,changes)=comparison_rows(c,&shared,p,group,metric,&page,search,known_a,known_b)?;
    let d=delta(&a["stats"],&b["stats"],known_a,known_b);
    result["summary"]=json!(summary(&a["stats"],&b["stats"],&d));
    result["delta"]=d;result["periodA"]=a;result["periodB"]=b;
    result["anchorDate"]=json!(p.anchor.to_string());result["preset"]=json!(p.preset);
    result["alignmentAdjusted"]=json!(p.adjusted);result["overlapDays"]=json!(p.a.intersect(p.b).map_or(0,Span::days));
    result["grain"]=json!(grain.name());result["trendA"]=json!(trend(c,&shared,p.a,grain,obs)?);result["trendB"]=json!(trend(c,&shared,p.b,grain,obs)?);
    result["rows"]=json!(rows);result["total"]=json!(total);result["changes"]=changes;
    Ok(result)
}
#[cfg(test)]
mod tests;
