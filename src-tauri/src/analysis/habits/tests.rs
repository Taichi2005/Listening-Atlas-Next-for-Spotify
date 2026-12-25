use super::*;
use rusqlite::params;
const A:&str="spotify:track:AAAAAAAAAAAAAAAAAAAAAA";
const B:&str="spotify:track:BBBBBBBBBBBBBBBBBBBBBB";
fn db()->Connection{let c=Connection::open_in_memory().unwrap();crate::ingest::init(&c).unwrap();c}
fn add(c:&Connection,source:&str,day:&str,sec:i64,ms:Option<i64>,media:&str,uri:&str,skip:Option<i64>){
    c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist,album,skipped) VALUES(?1,?2,?3,?4,?5,'Synthetic','Artist','Album',?6)",params![source,midnight_jst(day).unwrap()+sec,ms,media,uri,skip]).unwrap();
}
fn ask(c:&Connection,o:Value)->Value{query(c,&o).unwrap()}
fn cell<'a>(r:&'a Value,w:u64,h:u64)->&'a Value{&r["heatmap"][usize::try_from(w*24+h).unwrap()]}
fn date_row<'a>(r:&'a Value,d:&str)->&'a Value{r["calendar"].as_array().unwrap().iter().find(|x|x["day"]==d).unwrap()}
#[test]
fn exact_jst_cells_and_source_and_flags(){
    let c=db();
    add(&c,"extended","2024-02-25",86399,Some(10),"music",A,Some(1)); // Sunday 23:59:59
    add(&c,"extended","2024-02-26",0,Some(30_000),"music",A,Some(0)); // Monday 00:00
    add(&c,"extended","2024-02-26",10,Some(0),"music",A,None);
    add(&c,"extended","2024-02-26",3600,None,"music",A,None);
    add(&c,"account","2024-02-26",0,Some(999999),"music",B,Some(1));
    let r=ask(&c,json!({}));assert_eq!(r["heatmap"].as_array().unwrap().len(),168);
    assert_eq!(cell(&r,6,23)["ms"],10);assert_eq!(cell(&r,0,0)["ms"],30000);
    assert_eq!(cell(&r,0,0)["plays"],1);assert_eq!(cell(&r,0,0)["zero"],1);assert_eq!(cell(&r,0,0)["skippedKnown"],1);
    assert_eq!(cell(&r,0,0)["skippedRate"],0.0);
    assert!(cell(&r,0,1)["ms"].is_null());assert_eq!(cell(&r,0,1)["status"],"unknown");assert!(cell(&r,0,1)["skippedRate"].is_null());
    assert_eq!(cell(&r,0,2)["status"],"outside");assert!(cell(&r,0,2)["ms"].is_null());
    assert_eq!(r["stats"]["events"],4);assert_eq!(r["stats"]["plays"],2);assert_eq!(r["stats"]["plays30"],1);
    assert_eq!(r["stats"]["ms"],30010);assert_eq!(r["stats"]["source"],"extended");
}
#[test]
fn zero_missing_empty_outside_and_partial_are_not_interchangeable(){
    let c=db();
    add(&c,"account","2024-02-27",0,Some(0),"music",A,None);
    add(&c,"account","2024-02-28",0,None,"music",A,None);
    add(&c,"account","2024-03-01",0,Some(1000),"music",A,None);
    add(&c,"account","2024-03-01",10,None,"music",B,None);
    let r=ask(&c,json!({"from":"2024-02-26","to":"2024-03-02"}));
    assert_eq!(r["calendarTotal"],6);assert_eq!(date_row(&r,"2024-02-26")["status"],"outside");
    assert_eq!(date_row(&r,"2024-02-27")["status"],"known");assert_eq!(date_row(&r,"2024-02-27")["ms"],0);
    assert_eq!(date_row(&r,"2024-02-28")["status"],"unknown");assert!(date_row(&r,"2024-02-28")["ms"].is_null());
    assert_eq!(date_row(&r,"2024-02-29")["status"],"empty");assert!(date_row(&r,"2024-02-29")["ms"].is_null());
    assert_eq!(date_row(&r,"2024-03-01")["status"],"partial");assert_eq!(date_row(&r,"2024-03-01")["ms"],1000);
    assert_eq!(r["stats"]["coveredDays"],4);assert!(r["stats"]["msPerCalendarDay"].is_null());
    assert_eq!(r["stats"]["msPerCoveredDay"],250.0);
}
#[test]
fn sessions_only_positive_and_gap_boundary_distinguishes_media(){
    let c=db();
    add(&c,"extended","2024-01-01",0,Some(30000),"music",A,None);
    add(&c,"extended","2024-01-01",1800,Some(5000),"podcast",B,None); // exact gap stays together
    add(&c,"extended","2024-01-01",3600,Some(0),"music",A,None);
    add(&c,"extended","2024-01-01",3601,Some(2000),"music",A,None); // positive gap 1801 → separate
    add(&c,"extended","2024-01-01",5401,None,"music",A,None);
    let r=ask(&c,json!({"sessionGapMinutes":30}));
    assert_eq!(r["sessions"]["count"],2);assert_eq!(r["sessions"]["events"],3);assert_eq!(r["sessions"]["ms"],37000);
    let old=&r["rows"][1];assert_eq!(old["observedSpanSeconds"],1800);assert_eq!(old["ms"],35000);assert_eq!(old["musicMs"],30000);assert_eq!(old["nonMusicMs"],5000);assert_eq!(old["mediaTypes"],2);
    assert_eq!(r["rows"][0]["ms"],2000);
    assert_eq!(ask(&c,json!({"sessionGapMinutes":31}))["sessions"]["count"],1);
    let m=ask(&c,json!({"media":"music","sessionGapMinutes":30}));assert_eq!(m["stats"]["ms"],32000);assert_eq!(m["sessions"]["count"],2);
    assert_eq!(m["stats"]["uniqueTracks"],1);
}
#[test]
fn streak_positive_days_and_observation_anchor(){
    let c=db();
    for d in ["2024-02-27","2024-02-28","2024-02-29","2024-03-02","2024-03-03"]{add(&c,"extended",d,0,Some(1),"music",A,None);}
    add(&c,"extended","2024-03-04",0,None,"music",A,None);
    let r=ask(&c,json!({}));assert_eq!(r["streak"]["longestDays"],3);
    assert_eq!(r["streak"]["longestFrom"],"2024-02-27");assert_eq!(r["streak"]["longestTo"],"2024-02-29");
    assert_eq!(r["streak"]["lastStreakDays"],2);assert_eq!(r["streak"]["currentDays"],0);assert_eq!(r["streak"]["anchorDate"],"2024-03-04");
    let r=ask(&c,json!({"from":"2024-03-02","to":"2024-03-03"}));
    assert_eq!(r["streak"]["currentDays"],2);assert_eq!(r["streak"]["longestDays"],2);
    let out=ask(&c,json!({"from":"2025-01-01","to":"2025-01-02"}));assert!(out["streak"]["currentDays"].is_null());
}
#[test]
fn empty_limits_and_summary_only(){
    let c=db();let r=ask(&c,json!({}));
    assert!(r["range"].is_null());assert_eq!(r["heatmap"].as_array().unwrap().len(),168);assert!(r["heatmap"].as_array().unwrap().iter().all(|x|x["status"]=="outside"&&x["ms"].is_null()));assert_eq!(r["sessions"]["count"],0);
    add(&c,"extended","2020-01-01",0,Some(1),"music",A,None);add(&c,"extended","2024-01-01",0,Some(2),"music",B,None);
    let full=ask(&c,json!({"calendarLimit":999999}));assert_eq!(full["calendar"].as_array().unwrap().len(),366);assert_eq!(full["calendar"].as_array().unwrap().last().unwrap()["day"],"2024-01-01");
    let part=ask(&c,json!({"calendarOffset":0,"calendarLimit":1}));assert_eq!(part["calendar"][0]["day"],"2020-01-01");
    let compact=ask(&c,json!({"summaryOnly":true}));assert_eq!(compact["stats"],full["stats"]);assert_eq!(compact["heatmap"],json!([]));assert_eq!(compact["calendar"],json!([]));assert!(compact["sessions"].is_null());
    for o in [json!({"from":"2024-02-30"}),json!({"sessionGapMinutes":4}),json!({"sessionGapMinutes":241}),json!({"calendarOffset":-1}),json!({"summaryOnly":"yes"}),json!({"from":"2024-01-02","to":"2024-01-01"})]{assert!(query(&c,&o).is_err(),"{o}");}
}
#[test]
fn one_hundred_thousand_bounded_sessions_and_sums(){
    let c=db();let ts=midnight_jst("2024-01-01").unwrap();
    c.execute("WITH RECURSIVE n(k) AS (SELECT 0 UNION ALL SELECT k+1 FROM n WHERE k<99999) INSERT INTO plays(source,ts,ms,media,uri,title) SELECT 'extended',?1+k*60,1000,'music',?2,'Synthetic' FROM n",params![ts,A]).unwrap();
    let r=ask(&c,json!({"limit":99999}));
    assert_eq!(r["stats"]["events"],100000);assert_eq!(r["stats"]["ms"],100000000);assert_eq!(r["sessions"]["count"],1);assert_eq!(r["sessions"]["ms"],100000000);
    assert_eq!(r["heatmap"].as_array().unwrap().iter().map(|x|x["events"].as_i64().unwrap()).sum::<i64>(),100000);
    assert_eq!(r["calendar"].as_array().unwrap().iter().map(|x|x["events"].as_i64().unwrap()).sum::<i64>(),100000);
}
