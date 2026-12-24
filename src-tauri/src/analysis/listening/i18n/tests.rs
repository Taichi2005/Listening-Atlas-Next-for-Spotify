use super::*;
use rusqlite::{params,Connection};

#[test]
fn generated_labels_are_keyed_without_rewriting_raw_values(){
    let mut v=json!({"columns":[{"key":"title","label":"タイトル"},{"key":"ms","label":"再生時間"}],
        "summary":[{"label":"再生時間","value":null,"unit":"ms"},{"label":"再生（0ms超）","value":0,"unit":"回"},{"label":"集計元","value":"長期履歴","unit":""}],
        "rows":[{"title":"再生時間","artist":"不明","album":"長期履歴","platform":"windows","reason_start":"playbtn","reason_end":null,"ms":0,"uri":"spotify:track:AAAAAAAAAAAAAAAAAAAAAA","detailKey":{"view":"track_detail","opts":{"uri":"spotify:track:AAAAAAAAAAAAAAAAAAAAAA"}}}],"note":"日本語"});
    annotate("history",&json!({}),&mut v);
    assert_eq!(v["columns"][0]["labelKey"],"data.listening.label.title");
    assert!(v["summary"][0]["value"].is_null());assert_eq!(v["summary"][1]["value"],0);
    assert_eq!(v["summary"][1]["unitKey"],"data.listening.unit.times");
    assert_eq!(v["summary"][2]["valueKey"],"data.listening.source.extended");
    let r=&v["rows"][0];assert_eq!(r["title"],"再生時間");assert_eq!(r["artist"],"不明");assert_eq!(r["album"],"長期履歴");
    assert!(r["titleKey"].is_null());assert!(r["artistKey"].is_null());assert!(r["albumKey"].is_null());
    assert_eq!(r["platform"],"windows");assert_eq!(r["platformKey"],"data.listening.platform.windows");
    assert_eq!(r["reason_startKey"],"data.listening.reason.playbtn");assert!(r["reason_endKey"].is_null());
    assert_eq!(r["detailKey"]["opts"]["uri"],r["uri"]);
}
#[test]
fn calendar_status_and_synthetic_names_are_distinct(){
    let mut r=json!({"note":"日本語","rail":[{"key":"2024-02","ms":0,"status":"known","statusLabel":"時間記録あり"}],
        "rows":[{"key":"2024-02-01","ms":null,"status":"empty","statusLabel":"記録なし"},{"key":"2024-02-02","ms":null,"status":"outside","statusLabel":"観測範囲外"}]});
    annotate("timeline",&json!({}),&mut r);
    assert_eq!(r["rail"][0]["statusLabelKey"],"data.timeline.known");assert_eq!(r["rail"][0]["ms"],0);
    assert_eq!(r["rows"][0]["statusLabelKey"],"data.timeline.empty");assert!(r["rows"][0]["ms"].is_null());
    assert_eq!(r["rows"][1]["statusLabelKey"],"data.timeline.outside");
    assert_eq!(r["rows"][1]["key"],"2024-02-02");
    let mut lists=json!({"rows":[{"listId":12,"title":"プレイリスト 12"}],"note":"日本語"});
    annotate("playlists",&json!({}),&mut lists);
    assert_eq!(lists["rows"][0]["titleKey"],"data.listening.playlist_number");assert_eq!(lists["rows"][0]["titleParams"]["number"],12);
    annotate("playlists",&json!({"listId":12}),&mut json!({"rows":[{"title":"プレイリスト 12"}]}));
    let mut song=json!({"rows":[{"title":"プレイリスト 12"}]});
    annotate("playlists",&json!({"listId":12}),&mut song);
    assert!(song["rows"][0]["titleKey"].is_null());
}
#[test]
fn wrapped_numeric_templates_and_personal_data_remain_separate(){
    let mut v=json!({"note":"日本語","rows":[
        {"name":"トップソング","metricLabel":"トップソング","value":3.0,"unit":"回","valueText":"3回","evidence":"公式Wrappedに名称あり"},
        {"metricLabel":"トップソング再生時間","value":3661000,"unit":"ms","valueText":"1時間1分1秒"},
        {"metricLabel":"再生時間","value":0,"unit":"ms","valueText":"0秒"},
        {"metricLabel":"名称","value":null,"valueText":null}],
        "official":{"available":true,"coverageNote":"日本語","stats":[{"label":"聴いた曲数","value":10,"unit":"曲"}],
        "ranks":{"genres":[{"nameCandidate":"不明","candidateEvidence":"同年度Daylistで同一概念IDに対応する一意の語彙（公式ジャンル名とは未確認）"}]},
        "identity":[{"category":"club","label":"クラブ（提供コード・名称未確認）","value":"名前","rawCode":"名前","nameEvidence":"名称未確認の提供原値"}]},
        "local":{"coverageNote":"日本語","stats":[{"label":"記録された再生時間","value":0,"unit":"ms"}]},
        "personal":[{"label":"再生時間","name":"トップソング","value":"本人補足"}]});
    annotate("year_review",&json!({}),&mut v);
    assert_eq!(v["rows"][0]["metricLabelKey"],"data.listening.label.top_track");
    assert_eq!(v["rows"][0]["valueTextParams"]["value"],3);assert_eq!(v["rows"][0]["valueText"],"3回");
    assert_eq!(v["rows"][0]["name"],"トップソング");assert!(v["rows"][0]["nameKey"].is_null());
    assert_eq!(v["rows"][1]["valueTextKey"],"data.listening.duration.hms");
    assert_eq!(v["rows"][1]["valueTextParams"],json!({"hours":1,"minutes":1,"seconds":1}));
    assert_eq!(v["rows"][2]["valueTextKey"],"data.listening.duration.zero");assert!(v["rows"][3]["valueTextKey"].is_null());
    assert_eq!(v["official"]["identity"][0]["labelKey"],"data.wrapped.identity.club_unknown");
    assert_eq!(v["official"]["identity"][0]["rawCode"],"名前");assert!(v["official"]["identity"][0]["valueKey"].is_null());
    assert!(v["official"]["ranks"]["genres"][0]["nameCandidateKey"].is_null());
    assert_eq!(v["personal"],json!([{"label":"再生時間","name":"トップソング","value":"本人補足"}]));
}
#[test]
fn detail_breakdown_keys_only_label_normalized_categories(){
    let mut v=json!({"note":"日本語","subject":{"identity":"uri","evidence":"同一の正規Spotify URI","title":"再生時間"},
        "stats":{"sourceLabel":"長期履歴","ms":null},"lifetimeStats":{"sourceLabel":"長期履歴","ms":0},
        "rows":[],"breakdown":{"skipped":[{"key":null,"label":"不明","count":5},{"key":0,"label":"いいえ","count":2},{"key":1,"label":"はい","count":1}],
        "reasonStart":[{"key":"playbtn","label":"playbtn","count":1}]}});
    annotate("track_detail",&json!({}),&mut v);
    assert_eq!(v["subject"]["evidenceKey"],"data.detail.identity.uri");assert!(v["subject"]["titleKey"].is_null());
    assert_eq!(v["stats"]["sourceLabelKey"],"data.listening.source.extended");assert!(v["stats"]["ms"].is_null());assert_eq!(v["lifetimeStats"]["ms"],0);
    assert_eq!(v["breakdown"]["skipped"][0]["labelKey"],"data.listening.unknown");
    assert_eq!(v["breakdown"]["skipped"][1]["labelKey"],"data.listening.no");assert_eq!(v["breakdown"]["skipped"][2]["labelKey"],"data.listening.yes");
    assert_eq!(v["breakdown"]["reasonStart"][0]["labelKey"],"data.listening.reason.playbtn");
}
#[test]
fn native_query_keeps_locale_independent_jst_and_annual_title_parameters(){
    let c=Connection::open_in_memory().unwrap();crate::ingest::init(&c).unwrap();
    let start=super::super::midnight_jst("2024-01-01").unwrap();
    c.execute("WITH RECURSIVE n(k) AS (SELECT 0 UNION ALL SELECT k+1 FROM n WHERE k<300) INSERT INTO plays(source,ts,ms,media,uri,title,artist,album,platform,reason_start) SELECT 'extended',?1+k*86400,30000,'music','spotify:track:AAAAAAAAAAAAAAAAAAAAAA','再生時間','不明','タイトル','windows','playbtn' FROM n",params![start]).unwrap();
    let q=|view:&str,opts:Value|crate::analysis::query(&c,view,&opts).unwrap();
    let ja=q("timeline",json!({"locale":"ja","month":"2024-02"}));
    let en=q("timeline",json!({"locale":"en","month":"2024-02"}));
    assert_eq!(ja,en);assert_eq!(ja["rows"].as_array().unwrap().len(),29);
    assert_eq!(ja["rows"][0]["key"],"2024-02-01");assert_eq!(ja["rows"][0]["ms"],30000);
    assert_eq!(ja["rows"][0]["statusLabelKey"],"data.timeline.known");
    let r=q("year_review",json!({"year":2024}));
    let titles=r["local"]["titles"].as_array().unwrap();
    let daily=titles.iter().find(|x|x["titleKey"]=="data.wrapped.title.daily").unwrap();
    assert_eq!(daily["reasonParams"]["days"],301);
    let repeater=titles.iter().find(|x|x["titleKey"]=="data.wrapped.title.repeater").unwrap();
    assert_eq!(repeater["reasonParams"]["percent"],"100.0");
    assert_eq!(r["local"]["tracks"][0]["name"],"再生時間");
    assert!(r["local"]["tracks"][0]["nameKey"].is_null());
}


#[test]
fn generated_display_names_are_searchable_in_all_five_locales(){
    let c=Connection::open_in_memory().unwrap();
    crate::ingest::init(&c).unwrap();
    c.execute_batch("INSERT INTO playlist_items(list_id,title) VALUES(12,'Synthetic one'),(13,'Synthetic two');
        INSERT INTO wrapped(year,metric,value) VALUES(2024,'total_ms',60000),(2024,'unique_tracks',10),(2024,'new_metric',7);").unwrap();
    for q in ["プレイリスト 12","Playlist 12","播放列表 12","播放清單 12","재생목록 12"]{
        let r=crate::analysis::query(&c,"playlists",&json!({"q":q})).unwrap();
        assert_eq!(r["total"],1,"{q}");
        assert_eq!(r["rows"][0]["listId"],12);
    }
    for q in ["総再生時間","Total listening time","总播放时长","總播放時間","총 재생 시간"]{
        let r=crate::analysis::query(&c,"wrapped",&json!({"year":2024,"q":q})).unwrap();
        assert_eq!(r["total"],1,"{q}");
        assert_eq!(r["rows"][0]["metric"],"total_ms");
    }
    let r=crate::analysis::query(&c,"wrapped",&json!({"year":2024,"q":"other official metric"})).unwrap();
    assert_eq!(r["total"],1);assert_eq!(r["rows"][0]["metric"],"new_metric");
}
