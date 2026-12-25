//! Native-only, one-use preview authorizations for history updates.
//! No ZIP path or database/digest value leaves Rust; no preview data survives
//! restart. All workers use the same import-job admission and cancellation gate.
use crate::{blocking, ingest::history_update, start_profile_job, storage, Atlas, STATE_ERR};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{atomic::Ordering, Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::State;
use uuid::Uuid;

const STALE: &str = "data.import.historyPreviewExpired";
const LIMIT: usize = 8;
const LIFETIME: Duration = Duration::from_secs(30 * 60);
pub(super) struct Preview {
    token: String,
    pub(super) zip: PathBuf,
    pub(super) expected: Value,
    created: Instant,
}
#[derive(Clone, Default)]
pub struct Updates(Arc<Mutex<HashMap<String, Preview>>>);
impl Updates {
    pub(super) fn clear(&self, id: &str) -> Result<(), String> {
        self.0.lock().map_err(|_| STATE_ERR)?.remove(id);
        Ok(())
    }
    pub(super) fn insert(&self, id: String, zip: PathBuf, expected: Value) -> Result<String, String> {
        for key in ["zipFingerprint", "dbFingerprint", "normalizedFingerprint"] {
            let digest = expected[key].as_str().ok_or(STALE)?;
            if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(STALE.into());
            }
        }
        let mut map = self.0.lock().map_err(|_| STATE_ERR)?;
        map.retain(|_, v| v.created.elapsed() < LIFETIME);
        if map.len() >= LIMIT && !map.contains_key(&id) {
            if let Some(old) = map
                .iter()
                .min_by_key(|(_, v)| v.created)
                .map(|(id, _)| id.clone())
            {
                map.remove(&old);
            }
        }
        let token = Uuid::new_v4().to_string();
        map.insert(
            id,
            Preview {
                token: token.clone(),
                zip,
                expected,
                created: Instant::now(),
            },
        );
        Ok(token)
    }
    pub(super) fn take(&self, id: &str, token: &str) -> Result<Preview, String> {
        let mut map = self.0.lock().map_err(|_| STATE_ERR)?;
        if !map
            .get(id)
            .is_some_and(|v| v.token == token && v.created.elapsed() < LIFETIME)
        {
            return Err(STALE.into());
        }
        map.remove(id).ok_or_else(|| STALE.into())
    }
    pub(super) fn discard(&self, id: &str, token: &str) -> Result<(), String> {
        let mut map = self.0.lock().map_err(|_| STATE_ERR)?;
        if map.get(id).is_some_and(|v| v.token == token) {
            map.remove(id);
        }
        Ok(())
    }
}

fn public_preview(mut value: Value, token: &str) -> Result<Value, String> {
    let obj = value.as_object_mut().ok_or(STALE)?;
    obj.remove("zipFingerprint");
    obj.remove("dbFingerprint");
    obj.remove("normalizedFingerprint");
    obj.insert("kind".into(), json!("history_update_preview"));
    obj.insert("token".into(), json!(token));
    Ok(value)
}

fn zip_filter(path: &Path) -> bool {
    path.extension()
        .and_then(|x| x.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("zip"))
        && path.is_file()
}
fn picker_title(locale: Option<&str>) -> &'static str {
    match locale {
        Some("en") => "Select the new Spotify history ZIP to preview",
        Some("zh-CN") => "选择新的 Spotify 播放历史 ZIP 以预览更新",
        Some("zh-TW") => "選擇新的 Spotify 播放記錄 ZIP 以預覽更新",
        Some("ko") => "업데이트를 미리 볼 새 Spotify 재생 기록 ZIP 선택",
        _ => "履歴更新をプレビューするSpotify履歴ZIPを選択",
    }
}
#[tauri::command]
pub async fn preview_history_update(
    id: String,
    locale: Option<String>,
    state: State<'_, Atlas>,
) -> Result<Option<String>, String> {
    let root = state.root.clone();
    let profile = id.clone();
    let db = blocking(move || storage::path(&root, &profile)).await?;
    let chosen = rfd::AsyncFileDialog::new()
        .set_title(picker_title(locale.as_deref()))
        .add_filter("ZIP", &["zip"])
        .pick_file()
        .await;
    let Some(file) = chosen else { return Ok(None) };
    let zip = file.path().to_path_buf();
    if !zip_filter(&zip) {
        return Err("data.import.localZip".into());
    }
    let updates = state.history_updates.clone();
    let profile = id.clone();
    start_profile_job(
        id,
        &state,
        "履歴更新のプレビューが完了しました",
        move |progress, cancel| {
            updates.clear(&profile)?;
            let c = storage::connect(&db, false)?;
            let expected = history_update::preview_progress(&c, &zip, progress, cancel)?;
            if cancel.load(Ordering::Acquire) {
                return Err("data.import.cancelled".into());
            }
            let token = updates.insert(profile.clone(), zip, expected.clone())?;
            if cancel.load(Ordering::Acquire) {
                updates.discard(&profile, &token)?;
                return Err("data.import.cancelled".into());
            }
            public_preview(expected, &token)
        },
    )
    .map(Some)
}
#[tauri::command]
pub async fn apply_history_update(
    id: String,
    token: String,
    state: State<'_, Atlas>,
) -> Result<String, String> {
    if Uuid::parse_str(&token)
        .map(|u| u.to_string() != token)
        .unwrap_or(true)
    {
        return Err(STALE.into());
    }
    let root = state.root.clone();
    let profile = id.clone();
    let db = blocking(move || storage::path(&root, &profile)).await?;
    let updates = state.history_updates.clone();
    let profile = id.clone();
    start_profile_job(
        id,
        &state,
        "履歴更新が完了しました",
        move |progress, cancel| {
            let preview = updates.take(&profile, &token)?;
            if cancel.load(Ordering::Acquire) {
                return Err("data.import.cancelled".into());
            }
            let mut c = storage::connect(&db, true)?;
            let mut result = history_update::commit_progress(
                &mut c,
                &preview.zip,
                &preview.expected,
                progress,
                cancel,
            )?;
            let obj = result.as_object_mut().ok_or(STALE)?;
            obj.remove("zipFingerprint");
            obj.remove("dbFingerprint");
            obj.remove("normalizedFingerprint");
            obj.insert("kind".into(), json!("history_update"));
            Ok(result)
        },
    )
}
#[tauri::command]
pub fn discard_history_update(
    id: String,
    token: String,
    state: State<'_, Atlas>,
) -> Result<(), String> {
    if id.len() > 36 || token.len() > 36 {
        return Err(STALE.into());
    }
    state.history_updates.discard(&id, &token)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn expected() -> Value {
        json!({"zipFingerprint":"a".repeat(64),"dbFingerprint":"b".repeat(64),"normalizedFingerprint":"c".repeat(64),"counts":{"added":42}})
    }
    #[test]
    fn token_bound_to_profile_and_single_use() {
        let m = Updates::default();
        let path = PathBuf::from("synthetic.zip");
        let token = m.insert("A".into(), path.clone(), expected()).unwrap();
        assert!(m.take("B", &token).is_err());
        m.discard("B", &token).unwrap();
        assert!(m.take("A", &token).is_ok());
        assert!(m.take("A", &token).is_err());
        let expired = m.insert("A".into(), path.clone(), expected()).unwrap();
        let next = m.insert("A".into(), path.clone(), expected()).unwrap();
        assert!(m.take("A", &expired).is_err());
        assert!(m.take("A", &next).is_ok());
        let token = m.insert("A".into(), path, expected()).unwrap();
        m.0.lock().unwrap().get_mut("A").unwrap().created = Instant::now() - LIFETIME;
        assert!(m.take("A", &token).is_err());
    }
    #[test]
    fn preview_public_has_no_digest_or_path() {
        let out = public_preview(expected(), "token").unwrap();
        assert!(
            out.get("dbFingerprint").is_none()
                && out.get("zipFingerprint").is_none()
                && out.get("normalizedFingerprint").is_none()
        );
        assert_eq!(out["counts"]["added"], 42);
        assert_eq!(out["kind"], "history_update_preview");
        assert_eq!(out["token"], "token");
    }
}
