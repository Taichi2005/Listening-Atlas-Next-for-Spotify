//! Anonymous deterministic fixtures only; never opens a stored profile.
use super::*;
use rusqlite::params;

const A:&str="spotify:track:AAAAAAAAAAAAAAAAAAAAAA";
const B:&str="spotify:track:BBBBBBBBBBBBBBBBBBBBBB";
const EP:&str="spotify:episode:CCCCCCCCCCCCCCCCCCCCCC";
const CH:&str="spotify:chapter:DDDDDDDDDDDDDDDDDDDDDD";
const BK:&str="spotify:audiobook:EEEEEEEEEEEEEEEEEEEEEE";
fn db()->Connection{let c=Connection::open_in_memory().unwrap();crate::ingest::init(&c).unwrap();c}
fn add(c:&Connection,source:&str,d:&str,s:i64,ms:Option<i64>,media:&str,uri:Option<&str>,title:&str,artist:&str,album:&str)->i64{
    c.execute("INSERT INTO plays(source,ts,ms,media,uri,title,artist,album,platform,reason_start,skipped) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,'windows','playbtn',0)",
        params![source,midnight_jst(d).unwrap()+s,ms,media,uri,title,artist,album]).unwrap();
    c.last_insert_rowid()
}
fn song(c:&Connection,d:&str,s:i64,ms:Option<i64>,uri:&str,title:&str)->i64{add(c,"extended",d,s,ms,"music",Some(uri),title,"Artist","Album")}
fn ask(c:&Connection,o:Value)->Value{query(c,&o).unwrap()}
fn sum(rows:&Value,k:&str)->i64{rows.as_array().unwrap().iter().filter_map(|r|r[k].as_i64()).sum()}
#[test]
fn jst_leap_day_utc_boundaries_and_existing_daily_totals_match(){
    let c=db();
    song(&c,"2024-02-28",86399,Some(777),A,"Yesterday");
    song(&c,"2024-02-29",0,Some(30000),A,"Midnight");
    song(&c,"2024-02-29",59,Some(0),A,"Zero");
    song(&c,"2024-02-29",60,None,A,"Unknown");
    song(&c,"2024-02-29",13*3600+20*60,Some(29000),B,"Afternoon");
    song(&c,"2024-02-29",86399,Some(1001),B,"Last second");
    song(&c,"2024-03-01",0,Some(888),A,"Tomorrow");
    add(&c,"account","2024-02-29",0,Some(999999),"music",Some(A),"Not added","Artist","Album");
    let r=ask(&c,json!({"day":"2024-02-29"}));
    assert_eq!(r["hours"].as_array().unwrap().len(),24);assert_eq!(r["minutes"],json!([]));
    assert_eq!(r["dayStats"]["events"],5);assert_eq!(r["dayStats"]["plays"],3);assert_eq!(r["dayStats"]["plays30"],1);
    assert_eq!(r["dayStats"]["zero"],1);assert_eq!(r["dayStats"]["missing"],1);assert_eq!(r["dayStats"]["ms"],60001);
    for k in ["events","plays","plays30","zero","missing","ms"]{assert_eq!(sum(&r["hours"],k),r["dayStats"][k].as_i64().unwrap(),"{k}");}
    assert_eq!(r["selection"]["fromAt"],"2024-02-29 00:00:00");assert_eq!(r["selection"]["toAtExclusive"],"2024-03-01 00:00:00");
    assert_eq!(r["rows"][0]["at"],"2024-02-29 00:00:00");
    assert_eq!(r["rows"][0]["ts"],midnight_jst("2024-02-29").unwrap());
    assert_eq!(r["rows"].as_array().unwrap().last().unwrap()["at"],"2024-02-29 23:59:59");
    let day=crate::analysis::query(&c,"timeline",&json!({"from":"2024-02-29","to":"2024-02-29","grain":"day"})).unwrap();
    for k in ["events","plays","zero","missing","ms"]{assert_eq!(day["rows"][0][k],r["dayStats"][k]);}
    assert_eq!(ask(&c,json!({"day":"2024-02-29","locale":"en"})),r);
}
#[test]
fn hour_minute_retain_full_rails_half_open_boundaries_and_empty_distinctions(){
    let c=db();
    song(&c,"2024-01-02",10*3600+30*60,Some(0),A,"Observed zero");
    song(&c,"2024-01-02",10*3600+30*60+59,Some(5000),A,"Observed last second");
    song(&c,"2024-01-02",10*3600+31*60,None,A,"Unknown next minute");
    song(&c,"2024-01-02",12*3600+10*60,None,B,"Last observed");
    let r=ask(&c,json!({"day":"2024-01-02","hour":10,"minute":30}));
    assert_eq!(r["hours"].as_array().unwrap().len(),24);assert_eq!(r["minutes"].as_array().unwrap().len(),60);
    assert_eq!(r["hours"][9]["status"],"outside");assert_eq!(r["hours"][10]["status"],"partial");assert_eq!(r["hours"][10]["partialCoverage"],true);
    assert_eq!(r["hours"][11]["status"],"empty");assert!(r["hours"][11]["ms"].is_null());
    assert_eq!(r["hours"][12]["status"],"unknown");assert!(r["hours"][12]["ms"].is_null());
    assert_eq!(r["minutes"][29]["status"],"outside");assert_eq!(r["minutes"][30]["ms"],5000);assert_eq!(r["minutes"][30]["zero"],1);
    assert_eq!(r["minutes"][31]["status"],"unknown");
    assert_eq!(r["selection"]["fromAt"],"2024-01-02 10:30:00");
    assert_eq!(r["selection"]["toAtExclusive"],"2024-01-02 10:31:00");
    assert_eq!(r["stats"]["events"],2);assert_eq!(r["stats"]["ms"],5000);assert_eq!(r["total"],2);
    assert_eq!(r["rows"][1]["at"],"2024-01-02 10:30:59");
    assert_eq!(sum(&r["minutes"],"events"),r["hours"][10]["events"].as_i64().unwrap());
    let out=ask(&c,json!({"day":"2024-01-03","hour":23,"minute":59}));
    assert_eq!(out["selection"]["toAtExclusive"],"2024-01-04 00:00:00");assert!(out["stats"]["ms"].is_null());assert_eq!(out["total"],0);
    assert!(out["hours"].as_array().unwrap().iter().all(|x|x["status"]=="outside"));
}
#[test]
fn exact_groups_rename_same_title_different_uri_and_uri_less_record_only(){
    let c=db();
    let old=add(&c,"extended","2024-02-01",1,Some(10),"music",Some(A),"Old","Z artist","A album");
    let new=add(&c,"extended","2024-02-01",2,Some(20),"music",Some(A),"New","A artist","Z album");
    song(&c,"2024-02-01",3,Some(30),B,"New");
    let n1=add(&c,"extended","2024-02-01",4,Some(0),"music",None,"New","A artist","Z album");
    let n2=add(&c,"extended","2024-02-01",5,None,"music",None,"New","A artist","Z album");
    let bad=add(&c,"extended","2024-02-01",6,Some(1),"music",Some("spotify:album:AAAAAAAAAAAAAAAAAAAAAA"),"New","A artist","Z album");
    for (i,u,m) in [(7,EP,"podcast"),(8,CH,"audiobook"),(9,BK,"audiobook")]{add(&c,"extended","2024-02-01",i,Some(2),m,Some(u),"Nonmusic","Author","Book");}
    let r=ask(&c,json!({"day":"2024-02-01"}));
    assert_eq!(r["trackTotal"],8);assert_eq!(r["total"],9);
    let tracks=r["tracks"].as_array().unwrap();
    let a=tracks.iter().find(|t|t["uri"]==A).unwrap();
    assert_eq!(a["events"],2);assert_eq!(a["ms"],30);assert_eq!(a["title"],"New");assert_eq!(a["artist"],"A artist");assert_eq!(a["album"],"Z album");
    assert_eq!(a["detailKey"]["opts"]["uri"],A);assert!(a["detailKey"]["opts"]["eventId"].is_null());
    assert_eq!(a["artworkKey"]["track"],A);
    assert_eq!(tracks.iter().find(|t|t["uri"]==B).unwrap()["events"],1);
    for id in [n1,n2,bad]{
        let t=tracks.iter().find(|t|t["representativeId"]==id).unwrap();
        assert_eq!(t["identity"],"event");assert_eq!(t["events"],1);assert_eq!(t["detailKey"]["view"],"play_detail");assert_eq!(t["detailKey"]["opts"]["id"],id);
        let e=r["rows"].as_array().unwrap().iter().find(|x|x["id"]==id).unwrap();
        assert_eq!(e["detailKey"]["view"],"play_detail");assert_eq!(e["recordKey"]["opts"]["id"],id);assert!(e["artworkKey"].is_null());
    }
    for id in [old,new]{
        let e=r["rows"].as_array().unwrap().iter().find(|x|x["id"]==id).unwrap();
        assert_eq!(e["detailKey"]["opts"]["eventId"],id);assert_eq!(e["recordKey"]["opts"]["id"],id);
        assert_eq!(e["platformKey"],"data.listening.platform.windows");
    }
    for uri in [EP,CH,BK]{
        let row=tracks.iter().find(|x|x["uri"]==uri).unwrap();
        assert_eq!(row["detailKey"]["view"],"track_detail");assert!(row["artworkKey"].is_null());
    }
    assert_eq!(tracks.iter().map(|t|t["events"].as_i64().unwrap()).sum::<i64>(),9);
}
#[test]
fn scoped_detail_links_preserve_hour_minute_media_and_fixed_outer_search(){
    let c=db();
    song(&c,"2024-01-01",13*3600+5,Some(10),A,"Needle");
    let id=song(&c,"2024-01-02",13*3600+20*60,Some(20),A,"Needle alias");
    song(&c,"2024-01-02",13*3600+20*60+25,Some(30),A,"Needle 2");
    song(&c,"2024-01-02",13*3600+20*60+30,Some(1000),A,"Different alias");
    song(&c,"2024-01-02",13*3600+21*60,Some(2000),A,"Needle outside minute");
    add(&c,"extended","2024-01-02",13*3600+20*60+40,Some(3000),"video",Some(A),"Needle video","Artist","Album");
    let r=ask(&c,json!({"day":"2024-01-02","hour":13,"minute":20,"media":"music","q":"Needle","from":"2024-01-01","to":"2024-01-03","rangeFrom":"2024-01-02","rangeTo":"2024-01-02"}));
    assert_eq!(r["stats"]["ms"],50);assert_eq!(r["stats"]["events"],2);assert_eq!(r["tracks"][0]["ms"],50);
    let opts=r["tracks"][0]["detailKey"]["opts"].clone();assert_eq!(opts["fromAt"],"2024-01-02 13:20:00");assert_eq!(opts["toAtExclusive"],"2024-01-02 13:21:00");assert_eq!(opts["scopeQ"],"Needle");assert_eq!(opts["media"],"music");
    let detail=crate::analysis::query(&c,"track_detail",&opts).unwrap();
    assert_eq!(detail["stats"]["ms"],50);assert_eq!(detail["stats"]["events"],2);
    assert_eq!(detail["lifetimeStats"]["ms"],6060);assert_eq!(detail["selection"]["fromAt"],opts["fromAt"]);
    let rec=crate::analysis::query(&c,"play_detail",&r["rows"][0]["recordKey"]["opts"]).unwrap();
    assert_eq!(rec["event"]["id"],id);assert_eq!(rec["event"]["at"],"2024-01-02 13:20:00");
}
#[test]
fn empty_day_outside_filters_and_invalid_bounds_are_safe(){
    let c=db();
    let r=ask(&c,json!({"day":"2024-02-29","hour":0}));
    assert_eq!(r["hours"].as_array().unwrap().len(),24);assert_eq!(r["minutes"].as_array().unwrap().len(),60);
    assert!(r["coverage"].is_null());assert!(r["stats"]["ms"].is_null());assert_eq!(r["rows"],json!([]));assert_eq!(r["tracks"],json!([]));
    assert!(r["hours"].as_array().unwrap().iter().all(|x|x["status"]=="outside"));
    for o in [json!({}),json!({"day":"2023-02-29"}),json!({"day":"2024-02-29","hour":24}),json!({"day":"2024-02-29","hour":-1}),json!({"day":"2024-02-29","hour":0,"minute":60}),json!({"day":"2024-02-29","minute":10}),json!({"day":"2024-02-29","hour":"3"}),json!({"day":"2024-02-29","from":"2024-03-01"}),json!({"day":"2024-02-29","rangeFrom":"2024-03-01"}),json!({"day":"2024-02-29","rangeFrom":"2024-03-01","rangeTo":"2024-02-29"}),json!({"day":"2024-02-29","trackOffset":-1}),json!({"day":"2024-02-29","offset":-1}),json!({"day":"9999-12-31"})]{
        assert!(query(&c,&o).is_err(),"{o}");
    }
}
#[test]
fn large_day_pages_events_and_tracks_independently_without_bulk_payload(){
    let c=db();let ts=midnight_jst("2024-03-01").unwrap();
    // 100,000 records with no URI: each is intentionally a distinct reference.
    c.execute("WITH RECURSIVE n(k) AS (SELECT 1 UNION ALL SELECT k+1 FROM n WHERE k<100000)
      INSERT INTO plays(source,ts,ms,media,title,artist,album)
      SELECT 'extended',?1,1000,'music','Anonymous','Artist','Album' FROM n",params![ts]).unwrap();
    let r=ask(&c,json!({"day":"2024-03-01","hour":0,"minute":0,"offset":999,"limit":99999,"trackOffset":777,"trackLimit":99999}));
    assert_eq!(r["total"],100000);assert_eq!(r["trackTotal"],100000);assert_eq!(r["rows"].as_array().unwrap().len(),200);assert_eq!(r["tracks"].as_array().unwrap().len(),200);assert_eq!(r["rows"][0]["id"],1000);assert_eq!(r["stats"]["ms"],100000000);assert_eq!(r["stats"]["events"],100000);
    assert_eq!(r["topTracks"].as_array().unwrap().len(),10);assert_eq!(r["hours"][0]["ms"],100000000);assert_eq!(r["minutes"][0]["ms"],100000000);
    assert!(r["tracks"].as_array().unwrap().iter().all(|x|x["events"]==1&&x["detailKey"]["view"]=="play_detail"));
    let out=ask(&c,json!({"day":"2024-03-01","offset":100001,"trackOffset":100001,"limit":1,"trackLimit":1}));
    assert_eq!(out["total"],100000);assert_eq!(out["trackTotal"],100000);assert_eq!(out["rows"],json!([]));assert_eq!(out["tracks"],json!([]));assert_eq!(out["topTracks"].as_array().unwrap().len(),10);
}
