//! Translation metadata for generated listening-domain text.
//! The fallback remains Japanese. Raw names, URIs, user notes and numeric values are never rewritten.
use serde_json::{json, Value};

fn put(o:&mut Value,field:&str,key:&str){
    if o.get(field).is_some_and(Value::is_string){
        o[format!("{field}Key")]=json!(key);
    }
}
fn params(o:&mut Value,field:&str,key:&str,p:Value){
    if o.get(field).is_some_and(Value::is_string){
        put(o,field,key);
        o[format!("{field}Params")]=p;
    }
}
fn label_key(s:&str)->Option<&'static str>{
    Some(match s{
        "再生時間" => "data.listening.label.playtime",
        "再生（0ms超）" => "data.listening.label.plays_positive",
        "再生した日" => "data.listening.label.active_days",
        "履歴記録" => "data.listening.label.events",
        "0msの記録" => "data.listening.label.zero_records",
        "時間不明" => "data.listening.label.unknown_duration",
        "集計元" => "data.listening.label.source",
        "月（JST）" => "data.listening.label.month_jst",
        "再生" => "data.listening.label.plays",
        "再生日時（JST）" => "data.listening.label.at_jst",
        "タイトル" => "data.listening.label.title",
        "アーティスト・番組" => "data.listening.label.artist_show",
        "アルバム" => "data.listening.label.album",
        "記録時間" => "data.listening.label.recorded_time",
        "種類" => "data.listening.label.media",
        "スキップ" => "data.listening.label.skipped",
        "一致する記録" => "data.listening.label.matched_records",
        "作品" => "data.listening.label.work",
        "順位" => "data.listening.label.rank",
        "名義" => "data.listening.label.artist",
        "30秒以上" => "data.listening.label.plays30",
        "再生日数" => "data.listening.label.play_days",
        "再訪日数" => "data.listening.label.revisit_days",
        "ランキング対象" => "data.listening.label.ranked_items",
        "保存の種類" => "data.listening.label.saved_kind",
        "保存項目" => "data.listening.label.saved_items",
        "追加日" => "data.listening.label.added_date",
        "リスト番号" => "data.listening.label.playlist_id",
        "一致する項目" => "data.listening.label.matched_items",
        "プレイリスト" => "data.listening.label.playlist",
        "項目数" => "data.listening.label.item_count",
        "追加日のある項目" => "data.listening.label.dated_items",
        "総再生時間" => "data.listening.label.total_time",
        "聴いた曲の数" => "data.listening.label.tracks_heard",
        "聴いたアーティスト数" => "data.listening.label.artists_heard",
        "ジャンル数" => "data.listening.label.genre_count",
        "聴き通したアルバム数" => "data.listening.label.completed_albums",
        "トップアーティスト再生時間" => "data.listening.label.top_artist_time",
        "再生した日数" => "data.listening.label.listening_days",
        "連続再生日数" => "data.listening.label.streak_days",
        "トップソング" => "data.listening.label.top_track",
        "トップソング再生時間" => "data.listening.label.top_track_time",
        "トップアーティスト" => "data.listening.label.top_artist",
        "トップアルバム" => "data.listening.label.top_album",
        "トップジャンル" => "data.listening.label.top_genre",
        "その他の公式指標" => "data.listening.label.official_other",
        "年度" => "data.listening.label.year",
        "公式指標" => "data.listening.label.official_metric",
        "名称" => "data.listening.label.name",
        "公式値" => "data.listening.label.official_value",
        "根拠" => "data.listening.label.evidence",
        "一致する公式項目" => "data.listening.label.matched_official",
        "記録日時（JST）" => "data.listening.label.record_jst",
        "シャッフル" => "data.listening.label.shuffle",
        "オフライン" => "data.listening.label.offline",
        "環境" => "data.listening.label.platform",
        "開始理由" => "data.listening.label.reason_start",
        "終了理由" => "data.listening.label.reason_end",
        "初回記録" => "data.listening.label.first_record",
        "直近記録" => "data.listening.label.last_record",
        "保存" => "data.listening.label.saved",
        "期間（JST）" => "data.listening.label.period_jst",
        "開始日" => "data.listening.label.start_date",
        "終了日" => "data.listening.label.end_date",
        "記録の状態" => "data.listening.label.record_status",
        "0ms" => "data.listening.label.zero_ms",
        "記録された再生分数" => "data.listening.label.count_minutes",
        "聴いた曲数" => "data.listening.label.count_tracks",
        "聴いたジャンル数" => "data.listening.label.count_genres",
        "完聴したアルバム数" => "data.listening.label.albums_finished",
        "発見アーティスト数" => "data.listening.label.artists_discovered",
        "リスニング年代の開始年" => "data.listening.label.era_start",
        "上位ファン指標（提供原値）" => "data.listening.label.fan_indicator",
        "クラブ指標（提供原値）" => "data.listening.label.club_indicator",
        "トップアルバム再生指標（提供原値）" => "data.listening.label.album_time_indicator",
        "アーティストレースの人数" => "data.listening.label.artist_race_count",
        "平均人気指標（提供原値）" => "data.listening.label.avg_popularity",
        "多言語指標（提供原値）" => "data.listening.label.multilingual_score",
        "平均テンポ指標（提供原値）" => "data.listening.label.avg_tempo",
        "Explicit指標（提供原値）" => "data.listening.label.explicit_indicator",
        "変化指標（提供原値）" => "data.listening.label.chaos_score",
        "夜間再生指標（提供原値）" => "data.listening.label.night_indicator",
        "トップアーティスト指標（提供原値）" => "data.listening.label.top_artist_indicator",
        "Chill指標（提供原値）" => "data.listening.label.chill_indicator",
        "Party指標（提供原値）" => "data.listening.label.party_indicator",
        "クラブ" => "data.listening.label.club",
        "役割" => "data.listening.label.role",
        "年代の区分" => "data.listening.label.decade_phase",
        "リスニング年齢" => "data.listening.label.listening_age",
        "記録された再生時間" => "data.listening.label.recorded_playtime",
        "音楽の再生時間" => "data.listening.label.music_playtime",
        "正の再生時間の記録" => "data.listening.label.positive_records",
        "聴いた日数" => "data.listening.label.days_heard",
        "最長連続再生日数" => "data.listening.label.longest_streak",
        "確認できる曲の数" => "data.listening.label.identifiable_tracks",
        "曲IDがある曲数" => "data.listening.label.track_ids",
        "確認できる名義の数" => "data.listening.label.artist_names",
        "全記録件数" => "data.listening.label.all_events",
        "再生時間の欠測" => "data.listening.label.missing_durations",
        _=>return None
    })
}
fn unit_key(s:&str)->Option<&'static str>{
    Some(match s{
        "回" => "data.listening.unit.times",
        "日" => "data.listening.unit.days",
        "件" => "data.listening.unit.records",
        "組" => "data.listening.unit.groups",
        "曲" => "data.listening.unit.tracks",
        "種" => "data.listening.unit.genres",
        "枚" => "data.listening.unit.albums",
        "分" => "data.listening.unit.minutes",
        "年" => "data.listening.unit.years",
        _=>return None
    })
}
fn source_key(s:&str)->Option<&'static str>{
    Some(match s{
        "長期履歴"=>"data.listening.source.extended",
        "通常履歴"=>"data.listening.source.account",
        "履歴なし"=>"data.listening.source.empty",
        "該当記録なし"=>"data.listening.source.no_match",
        _=>return None
    })
}
fn label(o:&mut Value){
    if let Some(k)=o["label"].as_str().and_then(label_key){put(o,"label",k);}
}
fn unit(o:&mut Value){
    if let Some(k)=o["unit"].as_str().and_then(unit_key){put(o,"unit",k);}
}
fn item(o:&mut Value){
    label(o);unit(o);
    if o["label"].as_str()==Some("集計元"){
        if let Some(k)=o["value"].as_str().and_then(source_key){put(o,"value",k);}
    }
}
fn each(v:Option<&mut Value>,mut action:impl FnMut(&mut Value)){
    if let Some(rows)=v.and_then(Value::as_array_mut){for row in rows{action(row);}}
}
fn enum_key(s:&str,kind:&str)->Option<String>{
    let valid=if kind=="platform"{
        ["android","ios","windows","macos","linux","web","other"].contains(&s)
    }else{
        ["trackdone","fwdbtn","backbtn","endplay","playbtn","appload","clickrow","remote","trackerror","logout","popup","unexpected-exit","unexpected-exit-while-paused","unknown","other"].contains(&s)
    };
    valid.then(||format!("data.listening.{kind}.{s}"))
}
fn event(o:&mut Value){
    for (field,kind) in [("platform","platform"),("reason_start","reason"),("reason_end","reason")]{
        if let Some(k)=o[field].as_str().and_then(|s|enum_key(s,kind)){put(o,field,&k);}
    }
}
fn detail(result:&mut Value){
    for key in ["selectedEvent","event"]{
        if let Some(o)=result.get_mut(key){if o.is_object(){event(o);}}
    }
    for key in ["stats","lifetimeStats"]{
        if let Some(o)=result.get_mut(key){
            if let Some(k)=o["sourceLabel"].as_str().and_then(source_key){put(o,"sourceLabel",k);}
        }
    }
    if let Some(s)=result.get_mut("subject"){
        if let Some(k)=match s["identity"].as_str(){
            Some("uri")=>Some("data.detail.identity.uri"),
            Some("fields")=>Some("data.detail.identity.fields"),
            Some("event")=>Some("data.detail.identity.event"),
            Some("artist")=>Some("data.detail.identity.artist"),
            Some("album")=>Some("data.detail.identity.album"),
            _=>None
        }{put(s,"evidence",k);}
    }
    if let Some(b)=result.get_mut("breakdown"){
        for (group,kind) in [("platform","platform"),("reasonStart","reason"),("reasonEnd","reason"),("skipped","flag"),("shuffle","flag"),("offline","flag")]{
            each(b.get_mut(group),|row|{
                let key=if row["key"].is_null(){Some("data.listening.unknown".to_owned())}
                    else if kind=="flag"{
                        Some(match row["key"].as_i64(){Some(1)=>"data.listening.yes",Some(0)=>"data.listening.no",_=>"data.listening.unknown"}.to_owned())
                    }else{row["key"].as_str().and_then(|s|enum_key(s,kind))};
                if let Some(k)=key{put(row,"label",&k);}
            });
        }
    }
}
fn timeline_row(row:&mut Value){
    if let Some(k)=match row["status"].as_str(){
        Some("empty")=>Some("data.timeline.empty"),Some("outside")=>Some("data.timeline.outside"),Some("unknown")=>Some("data.timeline.unknown"),
        Some("partial")=>Some("data.timeline.partial"),Some("known")=>Some("data.timeline.known"),_=>None
    }{put(row,"statusLabel",k);}
}
fn wrapped_evidence(s:&str)->Option<&'static str>{
    Some(match s{
        "公式Wrappedに概念IDのみ（名称未提供）"=>"data.wrapped.evidence.identifier",
        "公式Wrappedに名称あり"=>"data.wrapped.evidence.official",
        "公式WrappedのURIと取込データの名称が一致"=>"data.wrapped.evidence.local",
        "公式Wrapped（同一URIに複数名称、名前は不明）"=>"data.wrapped.evidence.ambiguous",
        "公式Wrappedの集計値"=>"data.wrapped.evidence.metric",
        "公式Wrapped（名称の提供・照合なし）"=>"data.wrapped.evidence.absent",
        _=>return None
    })
}
fn value_text(row:&mut Value){
    if !row["valueText"].is_string()||row["value"].is_null(){return;}
    let unit=row["unit"].as_str().unwrap_or("").to_owned();
    let v=row["value"].clone();
    let n=v.as_i64().or_else(||v.as_f64().and_then(|x|(x.is_finite()&&x.fract()==0.0&&x>=0.0&&x<i64::MAX as f64).then_some(x as i64)));
    if unit=="ms"{
        if let Some(ms)=n.filter(|n|*n>=0){
            let seconds=ms/1000;
            let (key,p)=if ms==0{("data.listening.duration.zero",json!({}))}
                else if ms<1000{("data.listening.duration.ms",json!({"ms":ms}))}
                else if seconds>=3600{("data.listening.duration.hms",json!({"hours":seconds/3600,"minutes":seconds/60%60,"seconds":seconds%60}))}
                else if seconds>=60{("data.listening.duration.ms_parts",json!({"minutes":seconds/60,"seconds":seconds%60}))}
                else{("data.listening.duration.seconds",json!({"seconds":seconds}))};
            params(row,"valueText",key,p);return;
        }
    }
    if let Some(suffix)=unit_key(&unit).and_then(|s|s.strip_prefix("data.listening.unit.")){
        let value=n.map(|n|json!(n)).unwrap_or(v);
        if value.is_number()||value.is_string(){params(row,"valueText",&format!("data.listening.value.{suffix}"),json!({"value":value}));}
    }
}
fn wrapped_row(row:&mut Value){
    if let Some(k)=row["metricLabel"].as_str().and_then(label_key){put(row,"metricLabel",k);}
    if let Some(k)=row["evidence"].as_str().and_then(wrapped_evidence){put(row,"evidence",k);}
    value_text(row);unit(row);
}
fn year_review(result:&mut Value){
    if let Some(o)=result.get_mut("official"){
        each(o.get_mut("stats"),item);
        let key=if o["available"]==true{"data.listening.note.official_available"}else{"data.listening.note.official_missing"};
        put(o,"coverageNote",key);
        each(o.get_mut("identity"),|r|{
            label(r);
            if r["nameEvidence"].as_str()==Some("名称未確認の提供原値"){
                put(r,"nameEvidence","data.wrapped.raw_identity_evidence");
                if let Some(k)=match r["category"].as_str(){
                    Some("club")=>Some("data.wrapped.identity.club_unknown"),
                    Some("role")=>Some("data.wrapped.identity.role_unknown"),
                    Some("decade_phase")=>Some("data.wrapped.identity.decade_unknown"),
                    _=>None
                }{put(r,"label",k);}
            }else if r["nameEvidence"].as_str()==Some("提供コードとSpotifyの公開名称が大小・区切りを除いて完全一致"){
                put(r,"nameEvidence","data.wrapped.public_identity_evidence");
            }
        });
        if let Some(ranks)=o.get_mut("ranks"){
            each(ranks.get_mut("genres"),|r|{
                // Candidate is official-data-adjacent metadata; only our explanatory label changes.
                if r["candidateEvidence"].as_str()==Some("同年度Daylistで同一概念IDに対応する一意の語彙（公式ジャンル名とは未確認）"){
                    put(r,"candidateEvidence","data.wrapped.candidate_evidence");
                }
            });
        }
    }
    if let Some(o)=result.get_mut("local"){
        each(o.get_mut("stats"),item);
        if let Some(p)=o.get_mut("previous"){each(p.get_mut("stats"),item);}
        put(o,"coverageNote","data.listening.note.year_local");
        // Local title/reason interpolation metadata is emitted at its original calculation site.
    }
}

fn playlist_metadata(r:&mut Value){
    if r["nameStatus"].as_str()!=Some("known"){
        if let Some(number)=r["listId"].as_i64(){
            params(r,"title","data.listening.playlist_number",json!({"number":number}));
        }
    }
    if let Some(key)=match r["nameStatus"].as_str(){
        Some("known")=>Some("data.listening.playlist_name_known"),
        Some("missing")=>Some("data.listening.playlist_name_missing"),
        Some("legacy")=>Some("data.listening.playlist_name_legacy"),
        _=>None
    } { put(r,"nameStatusLabel",key); }
}

pub(super) fn annotate(view:&str,opts:&Value,result:&mut Value){
    if !matches!(view,"overview"|"timeline"|"history"|"rankings"|"library"|"playlists"|"wrapped"|"year_review"|"play_detail"|"track_detail"|"artist_detail"|"album_detail"){return;}
    each(result.get_mut("columns"),label);
    each(result.get_mut("summary"),item);
    let note=match view{
        "overview"=>"data.listening.note.overview","timeline"=>"data.listening.note.timeline",
        "history"=>"data.listening.note.history","rankings"=>"data.listening.note.rankings","library"=>"data.listening.note.library",
        "playlists" if !opts["listId"].is_null()=>"data.listening.note.playlist_detail",
        "playlists"=>"data.listening.note.playlists","wrapped"|"year_review"=>"data.listening.note.wrapped",
        "play_detail"=>"data.listening.note.play_detail",
        _=>"data.listening.note.detail",
    };
    put(result,"note",note);
    match view{
        "timeline"=>{each(result.get_mut("rows"),timeline_row);each(result.get_mut("rail"),timeline_row);}
        "history"=>each(result.get_mut("rows"),event),
        "play_detail"|"track_detail"|"artist_detail"|"album_detail"=>{each(result.get_mut("rows"),event);detail(result);}
        "playlists"=>{
            if opts["listId"].is_null(){each(result.get_mut("rows"),playlist_metadata);}
            if let Some(r)=result.get_mut("playlist"){if r.is_object(){playlist_metadata(r);}}
        },
        "wrapped"|"year_review"=>{each(result.get_mut("rows"),wrapped_row);if view=="year_review"{year_review(result);}},
        _=>{}
    }
}
// Search generated Wrapped display names in all supported locales. This does not
// alter the underlying official metric or search/translate any private name.
pub(super) fn metric_label_matches(label:&str,q:&str)->bool {
    let names:&[&str]=match label{
        "総再生時間"=>&["総再生時間","Total listening time","总播放时长","總播放時間","총 재생 시간"],
        "聴いた曲の数"=>&["聴いた曲の数","Tracks heard","听过的曲目数","聆聽的歌曲數","들은 곡 수"],
        "聴いたアーティスト数"=>&["聴いたアーティスト数","Artists heard","听过的艺人数","聆聽的藝人數","들은 아티스트 수"],
        "ジャンル数"=>&["ジャンル数","Genres","流派数","曲風數","장르 수"],
        "聴き通したアルバム数"=>&["聴き通したアルバム数","Albums listened through","完整听过的专辑数","完整聆聽的專輯數","끝까지 들은 앨범 수"],
        "トップアーティスト再生時間"=>&["トップアーティスト再生時間","Top artist listening time","最常听艺人的播放时长","最常聽藝人的播放時間","최고 아티스트 재생 시간"],
        "再生した日数"=>&["再生した日数","Listening days","播放天数","播放天數","재생 일수"],
        "連続再生日数"=>&["連続再生日数","Consecutive listening days","连续播放天数","連續播放天數","연속 재생 일수"],
        "トップソング"=>&["トップソング","Top track","热门曲目","最常聽歌曲","최고 곡"],
        "トップソング再生時間"=>&["トップソング再生時間","Top track listening time","热门曲目播放时长","最常聽歌曲播放時間","최고 곡 재생 시간"],
        "トップアーティスト"=>&["トップアーティスト","Top artist","最常听艺人","最常聽藝人","최고 아티스트"],
        "トップアルバム"=>&["トップアルバム","Top album","热门专辑","最常聽專輯","최고 앨범"],
        "トップジャンル"=>&["トップジャンル","Top genre","热门流派","最常聽曲風","최고 장르"],
        "その他の公式指標"=>&["その他の公式指標","Other official metric","其他官方指标","其他官方指標","기타 공식 지표"],
        _=>&[]
    };
    let needle=q.to_lowercase();
    names.iter().any(|s|s.to_lowercase().contains(&needle))
}
#[cfg(test)]
mod tests;
