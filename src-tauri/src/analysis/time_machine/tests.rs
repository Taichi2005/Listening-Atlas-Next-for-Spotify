use super::*;
use rusqlite::params;
const A:&str="spotify:track:AAAAAAAAAAAAAAAAAAAAAA";const B:&str="spotify:track:BBBBBBBBBBBBBBBBBBBBBB";const C:&str="spotify:track:CCCCCCCCCCCCCCCCCCCCCC";const D:&str="spotify:track:DDDDDDDDDDDDDDDDDDDDDD";
fn db()->Connection{let c=Connection::open_in_memory().unwrap();crate::ingest::init(&c).unwrap();c}
fn insert(c:&Connection,source:&str,date:&str,sec:i64,ms:Option<i64>,uri:Option<&str>,title:&str,artist:&str,album:&str){
    c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist,album) VALUES(?1,?2,?3,'music',?4,?5,?6,?7)",params![source,super::super::listening::midnight_jst(date).unwrap()+sec,ms,uri,title,artist,album]).unwrap();
}
fn song(c:&Connection,d:&str,ms:Option<i64>,u:&str,title:&str){insert(c,"extended",d,0,ms,Some(u),title,"Artist","Album")}
fn q(c:&Connection,o:Value)->Value{query(c,&o).unwrap()}
fn find<'a>(r:&'a Value,uri:&str)->&'a Value{r["rows"].as_array().unwrap().iter().find(|x|x["uri"]==uri).unwrap()}
#[test]
fn recorded_anchor_iso_week_53_and_no_double_count(){
    let c=db();
    song(&c,"2019-12-23",Some(1000),A,"Prior");
    song(&c,"2019-12-26",Some(2000),A,"Prior");
    song(&c,"2020-12-28",Some(3000),A,"Current");
    song(&c,"2020-12-31",Some(4000),B,"Current B");
    insert(&c,"account","2020-12-31",0,Some(999999),Some(A),"Ignore","Artist","Album");
    let r=q(&c,json!({"preset":"last_year_week"}));
    assert_eq!(r["anchorDate"],"2020-12-31");assert_eq!(r["alignmentAdjusted"],true);
    assert_eq!(r["periodA"]["from"],"2020-12-28");assert_eq!(r["periodA"]["to"],"2020-12-31");
    assert_eq!(r["periodB"]["from"],"2019-12-23");assert_eq!(r["periodB"]["to"],"2019-12-26");
    assert_eq!(r["periodA"]["stats"]["ms"],7000);assert_eq!(r["periodB"]["stats"]["ms"],3000);
    assert_eq!(r["delta"]["ms"],4000);assert_eq!(r["trendA"][0]["ms"],7000);assert_eq!(r["trendB"][0]["ms"],3000);
    assert_eq!(find(&r,A)["status"],"continued");assert_eq!(find(&r,B)["status"],"new");
}
#[test]
fn exact_uri_ties_rank_changes_and_actual_metadata_search(){
    let c=db();
    insert(&c,"extended","2024-01-02",0,Some(10000),Some(A),"Old","Z artist","A album");
    song(&c,"2024-01-03",Some(20000),B,"B");
    song(&c,"2024-01-03",Some(20000),D,"D");
    insert(&c,"extended","2024-02-01",0,Some(10000),Some(A),"New","A artist","Z album");
    insert(&c,"extended","2024-02-02",0,Some(30000),Some(A),"Latest","B artist","Y album");
    song(&c,"2024-02-02",Some(20000),B,"B");
    song(&c,"2024-02-03",Some(20000),C,"C");
    let base=json!({"from":"2024-02-01","to":"2024-02-04","compareFrom":"2024-01-01","compareTo":"2024-01-03","metric":"time"});
    let r=q(&c,base.clone());let a=find(&r,A);let b=find(&r,B);let c1=find(&r,C);let d=find(&r,D);
    assert_eq!(a["rankA"],1);assert_eq!(a["rankB"],3);assert_eq!(a["rankChange"],2);
    assert_eq!(a["msA"],40000);assert_eq!(a["msB"],10000);
    assert_eq!(a["title"],"Latest");assert_eq!(a["artist"],"B artist");assert_eq!(a["album"],"Y album");
    assert_eq!(b["rankA"],2);assert_eq!(c1["rankA"],2);assert_eq!(c1["tiesA"],2);
    assert_eq!(b["rankB"],1);assert_eq!(d["rankB"],1);
    assert_eq!(c1["status"],"new");assert!(c1["rankB"].is_null());assert_eq!(d["status"],"out");
    assert_eq!(r["changes"],json!({"continued":2,"new":1,"out":1,"unobserved":0}));
    assert_eq!(r["periodA"]["stats"]["ms"],80000);assert_eq!(r["periodB"]["stats"]["ms"],50000);
    let mut search=base;search["q"]=json!("Old");let s=q(&c,search);
    assert_eq!(s["total"],1);assert_eq!(s["rows"][0]["msA"],40000);assert_eq!(s["rows"][0]["rankA"],1);
    assert_eq!(s["periodA"]["stats"]["ms"],80000);
}
#[test]
fn rank_30s_metric_keeps_positive_totals_and_unobserved_is_not_new(){
    let c=db();
    song(&c,"2024-01-01",Some(29999),A,"A");song(&c,"2024-01-01",Some(30000),B,"B");
    song(&c,"2024-02-01",Some(30000),A,"A");song(&c,"2024-02-01",Some(10000),A,"A");
    song(&c,"2024-03-01",None,A,"A"); // wholly missing durations
    let r=q(&c,json!({"from":"2024-02-01","to":"2024-02-01","compareFrom":"2024-01-01","compareTo":"2024-01-01","metric":"plays30"}));
    assert_eq!(find(&r,A)["rankA"],1);assert!(find(&r,A)["rankB"].is_null());
    assert_eq!(find(&r,A)["playsB"],1);assert_eq!(find(&r,A)["msB"],29999);assert_eq!(find(&r,A)["plays30B"],0);
    assert_eq!(find(&r,A)["playsA"],2);assert_eq!(find(&r,A)["msA"],40000);assert_eq!(find(&r,A)["status"],"new");
    let missing=q(&c,json!({"from":"2024-02-01","to":"2024-02-01","compareFrom":"2024-03-01","compareTo":"2024-03-01"}));
    assert_eq!(find(&missing,A)["status"],"unobserved");assert!(find(&missing,A)["playsB"].is_null());
    assert_eq!(missing["changes"]["unobserved"],1);assert_eq!(missing["changes"]["new"],0);assert!(missing["delta"]["ms"].is_null());
}
#[test]
fn calendar_boundary_partial_coverage_overlap_and_previous_equal_days(){
    let c=db();
    song(&c,"2024-02-28",Some(0),A,"A");song(&c,"2024-02-29",Some(1000),A,"A");
    song(&c,"2024-03-01",Some(2000),B,"B");song(&c,"2024-03-03",None,C,"C");
    let r=q(&c,json!({"from":"2024-02-27","to":"2024-03-01","compareFrom":"2024-02-29","compareTo":"2024-03-03","grain":"month"}));
    assert_eq!(r["overlapDays"],2);assert_eq!(r["periodA"]["coveredDays"],3);assert_eq!(r["periodA"]["coverageStatus"],"partial");
    assert!(r["periodA"]["stats"]["msPerCalendarDay"].is_null());
    assert_eq!(r["periodA"]["stats"]["ms"],3000);assert_eq!(r["periodB"]["stats"]["ms"],3000);
    assert_eq!(r["trendA"][0]["key"],"2024-02");assert_eq!(r["trendA"][0]["ms"],1000);assert_eq!(r["trendA"][1]["ms"],2000);
    assert_eq!(r["trendB"][1]["status"],"partial");
    let p=q(&c,json!({"from":"2024-03-01","to":"2024-03-03"}));assert_eq!(p["preset"],"previous_period");
    assert_eq!(p["periodB"]["from"],"2024-02-27");assert_eq!(p["periodB"]["to"],"2024-02-29");
}
#[test]
fn names_no_uri_and_artist_album_media_grouping(){
    let c=db();
    insert(&c,"extended","2024-01-01",0,Some(1000),None,"Same","Artist A","Album");
    insert(&c,"extended","2024-02-01",0,Some(2000),None,"Same","Artist A","Album");
    insert(&c,"extended","2024-02-01",1,Some(3000),None,"Same","Artist B","Album");
    song(&c,"2024-02-01",Some(4000),A,"Same");
    let base=json!({"from":"2024-02-01","to":"2024-02-01","compareFrom":"2024-01-01","compareTo":"2024-01-01"});
    let r=q(&c,base.clone());assert_eq!(r["total"],3);
    let old=r["rows"].as_array().unwrap().iter().find(|x|x["artist"]=="Artist A").unwrap();
    assert_eq!(old["status"],"continued");assert!(old["uri"].is_null());assert_eq!(old["detailKey"]["opts"]["artist"],"Artist A");
    let mut album=base;album["group"]=json!("album");let r=q(&c,album);
    assert_eq!(r["total"],3);assert_eq!(r["rows"][0]["detailKey"]["view"],"album_detail");
}
#[test]
fn invalid_empty_and_huge_ranges_are_bounded(){
    let c=db();let r=q(&c,json!({}));assert!(r["periodA"].is_null());assert_eq!(r["rows"],json!([]));
    for o in [json!({"from":"2024-01-01"}),json!({"from":"2024-02-30","to":"2024-03-01"}),json!({"from":"2024-01-02","to":"2024-01-01"}),json!({"compareFrom":"2024-01-01","compareTo":"2024-01-02","preset":"custom"}),json!({"metric":"invalid"}),json!({"offset":-1}),json!({"from":"1800-01-01","to":"2100-01-01","compareFrom":"1800-01-01","compareTo":"2100-01-01","grain":"week"})]{assert!(query(&c,&o).is_err(),"{o}");}
}
#[test]
fn hundred_thousand_rows_aggregate_pagination_and_sums(){
    let c=db();let ts=super::super::listening::midnight_jst("2024-01-01").unwrap();
    c.execute("WITH RECURSIVE n(k) AS (SELECT 0 UNION ALL SELECT k+1 FROM n WHERE k<99999) INSERT INTO plays(source,ts,ms,media,title,artist,album) SELECT 'extended',?1+k*60,1000,'music','Synthetic '||(k%500),'Artist','Album' FROM n",params![ts]).unwrap();
    let r=q(&c,json!({"from":"2024-02-01","to":"2024-03-31","compareFrom":"2024-01-01","compareTo":"2024-01-31","limit":100000,"offset":100,"metric":"plays"}));
    assert_eq!(r["total"],500);assert_eq!(r["rows"].as_array().unwrap().len(),200);
    assert_eq!(r["periodA"]["stats"]["events"].as_i64().unwrap()+r["periodB"]["stats"]["events"].as_i64().unwrap(),100000);
    assert_eq!(r["changes"]["continued"],500);
    assert_eq!(r["trendA"].as_array().unwrap().iter().filter_map(|x|x["ms"].as_i64()).sum::<i64>(),r["periodA"]["stats"]["ms"].as_i64().unwrap());
}
