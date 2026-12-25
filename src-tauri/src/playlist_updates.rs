//! Native-only preview and explicit confirmation for playlist metadata repair.
//! Both phases use the existing per-profile import gate, a separate token
//! store, and exact in-transaction revalidation. A ZIP path, a fingerprint,
//! and any actual name are never returned by a repair job.
use crate::{blocking, ingest::playlist_refresh, start_profile_job, storage, Atlas};
use serde_json::{json, Map, Value};
use std::{path::Path, sync::atomic::Ordering};
use tauri::State;
use uuid::Uuid;

const STALE: &str = "data.playlist.previewExpired";
const HISTORY_STALE: &str = "data.import.historyPreviewExpired";
fn stale(e: String) -> String {
    if e == HISTORY_STALE { STALE.into() } else { e }
}
fn picker_title(locale: Option<&str>) -> &'static str {
    match locale {
        Some("en") => "Select the original Account Data ZIP to restore playlist names",
        Some("zh-CN") => "选择原始 Account Data ZIP 以恢复播放列表名称",
        Some("zh-TW") => "選擇原始 Account Data ZIP 以復原播放清單名稱",
        Some("ko") => "재생목록 이름을 복원할 원본 Account Data ZIP 선택",
        _ => "プレイリスト名を復元する元のAccount Data ZIPを選択",
    }
}
fn zip_filter(path: &Path) -> bool {
    path.extension().and_then(|x|x.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("zip"))
        && path.is_file()
}
// Return only an explicit allowlist of scalar counts/flags, not attacker- or
// source-controlled strings. The expected value stays in the native store.
fn public_result(value: &Value, token: Option<&str>) -> Result<Value,String> {
    let mut out = Map::new();
    for key in ["lists","items","namedLists","missingNames","emptyLists","alreadyKnown","toRestore","restorableNamedLists","heldEmptyLists"] {
        let n=value[key].as_u64().ok_or(STALE)?;
        out.insert(key.into(),json!(n));
    }
    for key in ["changed","noChange","knownAccountReceipt"] {
        let flag=value[key].as_bool().ok_or(STALE)?;
        out.insert(key.into(),json!(flag));
    }
    let evidence=value["match"].as_str().ok_or(STALE)?;
    if !matches!(evidence,"normalized_items"|"known_playlist_zip") || value["accountVerified"]!=false {
        return Err(STALE.into());
    }
    out.insert("match".into(),json!(evidence));
    out.insert("accountVerified".into(),json!(false));
    out.insert("kind".into(),json!(if token.is_some(){"playlist_refresh_preview"}else{"playlist_refresh"}));
    if let Some(t)=token { out.insert("token".into(),json!(t)); }
    Ok(Value::Object(out))
}
fn valid_token(token:&str)->bool {
    Uuid::parse_str(token).is_ok_and(|u|u.to_string()==token)
}

#[tauri::command]
pub async fn preview_playlist_refresh(id:String,locale:Option<String>,state:State<'_,Atlas>)->Result<Option<String>,String>{
    let root=state.root.clone();
    let profile=id.clone();
    let db=blocking(move||storage::path(&root,&profile)).await?;
    let picked=rfd::AsyncFileDialog::new().set_title(picker_title(locale.as_deref())).add_filter("ZIP",&["zip"]).pick_file().await;
    let Some(file)=picked else{return Ok(None)};
    let zip=file.path().to_path_buf();
    if !zip_filter(&zip){return Err("data.import.localZip".into())}
    let updates=state.playlist_updates.clone();
    let profile=id.clone();
    start_profile_job(id,&state,"プレイリスト名の復元プレビューができました",move|progress,cancel|{
        updates.clear(&profile)?;
        let c=storage::connect(&db,false)?;
        let expected=playlist_refresh::preview(&c,&zip,progress,cancel)?;
        if cancel.load(Ordering::Acquire){return Err("data.import.cancelled".into())}
        // Reject unexpected result shape before retaining the private preview.
        public_result(&expected,None)?;
        let token=updates.insert(profile.clone(),zip,expected.clone()).map_err(stale)?;
        if cancel.load(Ordering::Acquire){
            updates.discard(&profile,&token)?;
            return Err("data.import.cancelled".into())
        }
        public_result(&expected,Some(&token))
    }).map(Some)
}
#[tauri::command]
pub async fn apply_playlist_refresh(id:String,token:String,state:State<'_,Atlas>)->Result<String,String>{
    if !valid_token(&token){return Err(STALE.into())}
    let root=state.root.clone();
    let profile=id.clone();
    let db=blocking(move||storage::path(&root,&profile)).await?;
    let updates=state.playlist_updates.clone();
    let profile=id.clone();
    start_profile_job(id,&state,"プレイリスト名を復元しました",move|progress,cancel|{
        let preview=updates.take(&profile,&token).map_err(stale)?;
        if cancel.load(Ordering::Acquire){return Err("data.import.cancelled".into())}
        let mut c=storage::connect(&db,true)?;
        let result=playlist_refresh::commit(&mut c,&preview.zip,&preview.expected,progress,cancel)?;
        public_result(&result,None)
    })
}
#[tauri::command]
pub fn discard_playlist_refresh(id:String,token:String,state:State<'_,Atlas>)->Result<(),String>{
    if id.len()>36||!valid_token(&token){return Err(STALE.into())}
    state.playlist_updates.discard(&id,&token).map_err(stale)
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::history_updates::Updates;
    fn result()->Value{
        json!({"lists":2,"items":4,"namedLists":1,"missingNames":1,"emptyLists":0,
              "alreadyKnown":0,"toRestore":1,"restorableNamedLists":1,"heldEmptyLists":0,"changed":true,"noChange":false,
              "match":"normalized_items","knownAccountReceipt":false,"accountVerified":false,
              "zipFingerprint":"a".repeat(64),"dbFingerprint":"b".repeat(64),"normalizedFingerprint":"c".repeat(64),
              "unexpectedPrivate":"Synthetic secret value"})
    }
    #[test]
    fn jobs_expose_only_counts_flags_and_a_preview_token(){
        let raw=result();
        let v=public_result(&raw,Some("synthetic-token")).unwrap();
        assert_eq!(v["kind"],"playlist_refresh_preview");
        assert_eq!(v["token"],"synthetic-token");
        assert_eq!(v["items"],4);
        for x in ["zipFingerprint","dbFingerprint","normalizedFingerprint","unexpectedPrivate"] {assert!(v.get(x).is_none())}
        assert!(public_result(&raw,None).unwrap().get("token").is_none());
        let mut invalid=raw.clone(); invalid["accountVerified"]=json!(true);
        assert!(public_result(&invalid,None).is_err());
        invalid=raw.clone(); invalid["match"]=json!("Synthetic untrusted result");
        assert!(public_result(&invalid,None).is_err());
        invalid=raw;invalid["items"]=json!("not a number");
        assert!(public_result(&invalid,None).is_err());
    }
    #[test]
    fn new_token_store_is_distinct_from_history_and_one_use(){
        let history=Updates::default();let repair=Updates::default();
        let path=std::path::PathBuf::from("synthetic.zip");
        let legacy=history.insert("profile-a".into(),path.clone(),result()).unwrap();
        let t=repair.insert("profile-a".into(),path,result()).unwrap();
        assert!(valid_token(&t));
        assert!(repair.take("profile-a",&legacy).is_err());
        assert!(repair.take("profile-b",&t).is_err());
        assert!(history.take("profile-a",&t).is_err());
        assert!(repair.take("profile-a",&t).is_ok());
        assert!(repair.take("profile-a",&t).is_err());
        assert!(history.take("profile-a",&legacy).is_ok());
    }
}
