mod analysis;
mod data_messages;
mod artwork;
mod ingest;
mod online_artwork;
mod online_permissions;
mod provider_state;
mod storage;
mod exports;
mod history_updates;
mod playlist_updates;

use serde::Serialize;
use serde_json::Value;
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
use tauri::{Manager, State};
use uuid::Uuid;

#[derive(Clone, Serialize)]
struct Job {
    id: String,
    phase: String,
    done: u64,
    total: u64,
    label: String,
    #[serde(rename = "labelKey")]
    label_key: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(rename = "errorKey", skip_serializing_if = "Option::is_none")]
    error_key: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
}
impl Job {
    fn localize_label(&mut self, label: &str) {
        if let Some(key) = data_messages::known_progress(label) {
            self.label = label.into();
            self.label_key = key;
        } else {
            self.label = "処理しています…".into();
            self.label_key = "data.job.working";
        }
    }
    fn localize_error(&mut self, error: String) {
        if let Some(key) = data_messages::key(&error) {
            self.error = Some(error);
            self.error_key = Some(key);
        } else {
            // A future/unexpected error must never leak a raw exception or
            // a private path into the progress response.
            self.error = Some("処理を完了できませんでした。".into());
            self.error_key = Some("data.error.generic");
        }
    }
}
struct Entry {
    profile: String,
    cancel: Arc<AtomicBool>,
    info: Job,
}
type Jobs = Arc<Mutex<VecDeque<Entry>>>;
struct Atlas {
    root: PathBuf,
    _instance: std::fs::File,
    jobs: Jobs,
    history_updates: history_updates::Updates,
    playlist_updates: history_updates::Updates,
    online: Arc<online_artwork::OnlineArtwork>,
    online_permissions: Arc<online_permissions::OnlinePermissions>,
    provider_state: Arc<provider_state::ProviderState>,
}
const STATE_ERR: &str = "処理状態を取得できません。アプリを起動し直してください。";
async fn blocking<T: Send + 'static>(
    op: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(op)
        .await
        .map_err(|_| "処理が中断されました。".to_owned())?
}
#[tauri::command]
async fn profiles(state: State<'_, Atlas>) -> Result<Vec<storage::Profile>, String> {
    let root = state.root.clone();
    blocking(move || storage::profiles(&root)).await
}
#[tauri::command]
async fn create_profile(name: String, state: State<'_, Atlas>) -> Result<storage::Profile, String> {
    let root = state.root.clone();
    blocking(move || storage::create(&root, &name)).await
}
#[tauri::command]
async fn query(
    id: String,
    view: String,
    opts: Value,
    state: State<'_, Atlas>,
) -> Result<Value, String> {
    if view.len() > 64 || !opts.is_object() || opts.to_string().len() > 16384 {
        return Err("検索条件が大きすぎるか不正です。".into());
    }
    let root = state.root.clone();
    blocking(move || {
        let db = storage::connect(&storage::path(&root, &id)?, false)?;
        // Multiple SELECTs in one screen must observe the same committed ZIP batch.
        let tx = db
            .unchecked_transaction()
            .map_err(|_| "データを読み出せません。")?;
        analysis::query(&tx, &view, &opts)
    })
    .await
}
#[tauri::command]
async fn mark(id: String, key: String, value: bool, state: State<'_, Atlas>) -> Result<(), String> {
    let root = state.root.clone();
    blocking(move || {
        storage::mark(
            &storage::connect(&storage::path(&root, &id)?, true)?,
            &key,
            value,
        )
    })
    .await
}
#[tauri::command]
fn job_status(job: String, state: State<'_, Atlas>) -> Result<Job, String> {
    state
        .jobs
        .lock()
        .map_err(|_| STATE_ERR)?
        .iter()
        .find(|x| x.info.id == job)
        .map(|x| x.info.clone())
        .ok_or_else(|| "ジョブが見つかりません。".into())
}
#[tauri::command]
fn cancel_job(job: String, state: State<'_, Atlas>) -> Result<(), String> {
    let mut list = state.jobs.lock().map_err(|_| STATE_ERR)?;
    let e = list
        .iter_mut()
        .find(|x| x.info.id == job)
        .ok_or("ジョブが見つかりません。")?;
    if e.info.phase == "running" {
        e.cancel.store(true, Ordering::Release);
        e.info.localize_label("キャンセルしています…")
    }
    Ok(())
}
#[tauri::command]
async fn pick_and_import(id: String, locale: Option<String>, state: State<'_, Atlas>) -> Result<Option<String>, String> {
    let root = state.root.clone();
    let profile = id.clone();
    let db = blocking(move || storage::path(&root, &profile)).await?;
    let chosen = rfd::AsyncFileDialog::new()
        .set_title(data_messages::dialog_title(locale.as_deref(), "data.dialog.import"))
        .add_filter("ZIP", &["zip"])
        .pick_files()
        .await;
    let Some(chosen) = chosen else {
        return Ok(None);
    };
    if chosen.is_empty() || chosen.len() > 3 {
        return Err("一度に選べるZIPは1〜3個です。".into());
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    for f in chosen {
        let p = f.path().to_path_buf();
        if !p
            .extension()
            .and_then(|x| x.to_str())
            .is_some_and(|x| x.eq_ignore_ascii_case("zip"))
            || !p.is_file()
        {
            return Err("ローカルのZIPファイルを選択してください。".into());
        }
        if paths.contains(&p) {
            return Err("同じZIPが複数選ばれています。".into());
        }
        paths.push(p);
    }
    start_import_job(id, db, paths, ImportKind::Full, &state)
}
#[derive(Clone, Copy)]
enum ImportKind {
    Full,
    Wrapped,
    Technical,
}
#[tauri::command]
async fn pick_and_refresh_wrapped(
    id: String,
    locale: Option<String>,
    state: State<'_, Atlas>,
) -> Result<Option<String>, String> {
    pick_refresh(id, &state, ImportKind::Wrapped, locale.as_deref()).await
}
#[tauri::command]
async fn pick_and_refresh_technical(
    id: String,
    locale: Option<String>,
    state: State<'_, Atlas>,
) -> Result<Option<String>, String> {
    pick_refresh(id, &state, ImportKind::Technical, locale.as_deref()).await
}
async fn pick_refresh(
    id: String,
    state: &Atlas,
    kind: ImportKind,
    locale: Option<&str>,
) -> Result<Option<String>, String> {
    let root = state.root.clone();
    let profile = id.clone();
    let db = blocking(move || storage::path(&root, &profile)).await?;
    let dialog = rfd::AsyncFileDialog::new();
    let dialog = match kind {
        ImportKind::Wrapped => dialog
            .set_title(data_messages::dialog_title(locale, "data.dialog.wrapped"))
            .add_filter(data_messages::dialog_title(locale, "data.dialog.filterWrapped"), &["zip", "json"]),
        ImportKind::Technical => dialog
            .set_title(data_messages::dialog_title(locale, "data.dialog.technical"))
            .add_filter(data_messages::dialog_title(locale, "data.dialog.filterTechnical"), &["zip"]),
        ImportKind::Full => return Err("取込方法が不正です。".into()),
    };
    let Some(f) = dialog.pick_file().await else {
        return Ok(None);
    };
    let p = f.path().to_path_buf();
    let ext = p
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !p.is_file()
        || !matches!(ext.as_str(), "zip" | "json")
        || matches!(kind, ImportKind::Technical) && ext != "zip"
    {
        return Err("対応するローカルファイルを選択してください。".into());
    }
    start_import_job(id, db, vec![p], kind, state)
}
#[tauri::command]
async fn put_wrapped_note(
    id: String,
    year: i64,
    category: String,
    rank: i64,
    label: String,
    uri: Option<String>,
    note: Option<String>,
    state: State<'_, Atlas>,
) -> Result<(), String> {
    let root = state.root.clone();
    blocking(move || {
        let db = storage::connect(&storage::path(&root, &id)?, true)?;
        ingest::wrapped_notes::init(&db)?;
        ingest::wrapped_notes::put(
            &db,
            year,
            &category,
            rank,
            &label,
            uri.as_deref(),
            note.as_deref(),
        )
    })
    .await
}
#[tauri::command]
async fn remove_wrapped_note(
    id: String,
    year: i64,
    category: String,
    rank: i64,
    state: State<'_, Atlas>,
) -> Result<(), String> {
    let root = state.root.clone();
    blocking(move || {
        let db = storage::connect(&storage::path(&root, &id)?, true)?;
        ingest::wrapped_notes::init(&db)?;
        ingest::wrapped_notes::remove(&db, year, &category, rank)
    })
    .await
}
fn start_import_job(
    id: String,
    db: PathBuf,
    paths: Vec<PathBuf>,
    kind: ImportKind,
    state: &Atlas,
) -> Result<Option<String>, String> {
    start_profile_job(id, state, "取込が完了しました", move |progress, flag| {
        let mut c = storage::connect(&db, true)?;
        match kind {
            ImportKind::Full => ingest::import(&mut c, &paths, progress, flag),
            ImportKind::Wrapped => {
                progress(0, 0, "Wrappedの元資料を確認しています…");
                let mut r = ingest::refresh_wrapped(&mut c, &paths[0], flag)?;
                r["kind"] = serde_json::json!("wrapped_refresh");
                Ok(r)
            }
            ImportKind::Technical => {
                let mut r = ingest::refresh_technical(&mut c, &paths[0], progress, flag)?;
                r["kind"] = serde_json::json!("technical_refresh");
                Ok(r)
            }
        }
    }).map(Some)
}
type JobProgress<'a> = dyn FnMut(u64,u64,&str) + 'a;
/// All import/update workers share the same profile and global concurrency gate.
fn start_profile_job(
    id: String,
    state: &Atlas,
    done_label:&'static str,
    operation: impl FnOnce(&mut JobProgress<'_>, &AtomicBool) -> Result<Value,String> + Send + 'static,
) -> Result<String,String> {
    let job = Uuid::new_v4().to_string();
    let jobs = state.jobs.clone();
    let flag = Arc::new(AtomicBool::new(false));
    {
        let mut entries = jobs.lock().map_err(|_| STATE_ERR)?;
        if entries
            .iter()
            .any(|e| e.info.phase == "running" && e.profile == id)
        {
            return Err("このプロフィールは取込中です。".into());
        }
        if entries.iter().filter(|e| e.info.phase == "running").count() >= 2 {
            return Err("別の取込が終わるまでお待ちください。".into());
        }
        while entries.len() >= 32 {
            if let Some(i) = entries.iter().position(|e| e.info.phase != "running") {
                entries.remove(i);
            } else {
                break;
            }
        }
        entries.push_back(Entry {
            profile: id,
            cancel: flag.clone(),
            info: Job {
                id: job.clone(),
                phase: "running".into(),
                done: 0,
                total: 0,
                label: "ZIPを確認しています…".into(),
                label_key: "data.job.checkingZip",
                error: None,
                error_key: None,
                result: None,
            },
        });
    }
    let key = job.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut progress = |done: u64, total: u64, label: &str| {
            if let Ok(mut list) = jobs.lock() {
                if let Some(e) = list.iter_mut().find(|e| e.info.id == key) {
                    e.info.done = done;
                    e.info.total = total;
                    if !flag.load(Ordering::Relaxed) {
                        e.info.localize_label(label)
                    }
                }
            }
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            operation(&mut progress, &flag)
        }))
        .unwrap_or_else(|_| Err("取込処理が中断されました。".into()));
        if let Ok(mut list) = jobs.lock() {
            if let Some(e) = list.iter_mut().find(|e| e.info.id == key) {
                match result {
                    Ok(value) => {
                        e.info.phase = "done".into();
                        e.info.localize_label(done_label);
                        e.info.result = Some(value)
                    }
                    Err(_) if flag.load(Ordering::Acquire) => {
                        e.info.phase = "cancelled".into();
                        e.info.localize_label("取込をキャンセルしました")
                    }
                    Err(error) => {
                        e.info.phase = "error".into();
                        e.info.localize_label("取込できませんでした");
                        e.info.localize_error(error)
                    }
                }
            }
        }
    });
    Ok(job)
}
fn wrapped_evidence_url(kind: &str) -> Result<&'static str, String> {
    match kind {
        "club" => Ok("https://newsroom.spotify.com/2025-wrapped/"),
        "role" => Ok("https://newsroom.spotify.com/2025-12-03/wrapped-clubs-overview/"),
        _ => Err("公式資料の種類が不正です。".into()),
    }
}
#[tauri::command]
async fn open_wrapped_evidence(kind: String) -> Result<(), String> {
    let url = wrapped_evidence_url(&kind)?;
    blocking(move || {
        open::that_detached(url).map_err(|_| "既定ブラウザーを開けませんでした。".into())
    })
    .await
}
fn entity_url(uri: &str) -> Result<String, String> {
    let mut p = uri.split(':');
    match (p.next(), p.next(), p.next(), p.next()) {
        (Some("spotify"), Some(kind @ ("track" | "artist" | "album")), Some(key), None)
            if key.len() == 22 && key.bytes().all(|b| b.is_ascii_alphanumeric()) =>
        {
            Ok(format!("https://open.spotify.com/{kind}/{key}"))
        }
        _ => Err("有効なSpotifyの曲・名義・アルバムIDがありません。".into()),
    }
}
#[tauri::command]
async fn open_entity(uri: String) -> Result<(), String> {
    let url = entity_url(&uri)?;
    blocking(move || {
        open::that_detached(url).map_err(|_| "既定ブラウザーを開けませんでした。".into())
    })
    .await
}
fn track_url(id: &str) -> Result<String, String> {
    let key = id.strip_prefix("spotify:track:").unwrap_or(id);
    if key.len() != 22 || !key.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("有効なSpotify曲IDがありません。".into());
    }
    Ok(format!("https://open.spotify.com/track/{key}"))
}
#[tauri::command]
async fn open_track(id: String) -> Result<(), String> {
    let url = track_url(&id)?;
    blocking(move || {
        open::that_detached(url).map_err(|_| "既定ブラウザーを開けませんでした。".into())
    })
    .await
}
#[tauri::command]
async fn artwork_lookup(
    id: String,
    keys: Vec<artwork::ArtworkKey>,
    state: State<'_, Atlas>,
) -> Result<Value, String> {
    if keys.len() > 16 {
        return Err("画像一覧の取得件数が多すぎます。".into());
    }
    let root = state.root.clone();
    blocking(move || {
        let c = storage::connect(&storage::path(&root, &id)?, true)?;
        artwork::init(&c)?;
        artwork::lookup(&c, &keys)
    })
    .await
}

#[tauri::command]
async fn pick_artwork(
    id: String,
    key: artwork::ArtworkKey,
    locale: Option<String>,
    state: State<'_, Atlas>,
) -> Result<Option<Value>, String> {
    let root = state.root.clone();
    let db = blocking(move || storage::path(&root, &id)).await?;
    let selected = rfd::AsyncFileDialog::new()
        .set_title(data_messages::dialog_title(locale.as_deref(), "data.dialog.artwork"))
        .add_filter(data_messages::dialog_title(locale.as_deref(), "data.dialog.filterArtwork"), &["png", "jpeg", "jpg", "webp"])
        .pick_file()
        .await;
    let Some(selected) = selected else {
        return Ok(None);
    };
    let path = selected.path().to_path_buf();
    blocking(move || {
        let c = storage::connect(&db, true)?;
        artwork::init(&c)?;
        artwork::put(&c, &key, &path).map(Some)
    })
    .await
}

#[tauri::command]
async fn remove_artwork(
    id: String,
    key: artwork::ArtworkKey,
    state: State<'_, Atlas>,
) -> Result<(), String> {
    let root = state.root.clone();
    blocking(move || {
        let c = storage::connect(&storage::path(&root, &id)?, true)?;
        artwork::init(&c)?;
        artwork::remove(&c, &key)
    })
    .await
}

#[tauri::command]
async fn online_artwork_enabled(id: String, state: State<'_, Atlas>) -> Result<bool, String> {
    let root = state.root.clone();
    let p = state.online_permissions.clone();
    blocking(move || p.enabled(&root, &id)).await
}

#[tauri::command]
async fn set_online_artwork(
    id: String,
    enabled: bool,
    state: State<'_, Atlas>,
) -> Result<(), String> {
    if !enabled {
        state.online_permissions.cancel(&id)?;
    }
    let root = state.root.clone();
    let permissions = state.online_permissions.clone();
    let online = state.online.clone();
    blocking(move || {
        let result = permissions.set(&root, &id, enabled);
        if !enabled {
            online.clear_profile(&id);
        }
        result
    })
    .await
}

#[tauri::command]
fn cancel_online_artwork(id: String, state: State<'_, Atlas>) -> Result<(), String> {
    state.online_permissions.cancel(&id)
}

fn no_online_item(key: &artwork::ArtworkKey, status: &str) -> Value {
    serde_json::json!({"key":key,"source":null,"data":null,"mbid":null,"status":status})
}

fn disabled_online(keys: &[artwork::ArtworkKey]) -> Value {
    serde_json::json!({"items":keys.iter().map(|k|no_online_item(k,"disabled")).collect::<Vec<_>>(),"pause":null})
}

/// When the app cannot persist its global circuit, never perform a fresh
/// network lookup. The caller must explicitly resume after the state is fixed.
fn state_block(online: &online_artwork::OnlineArtwork) -> Result<(), String> {
    if online.current_pause().is_none() {
        online.restore_pause(&provider_state::marker())?;
    }
    Ok(())
}

async fn online_artwork_request(
    id: String,
    keys: Vec<artwork::ArtworkKey>,
    state: State<'_, Atlas>,
    cache_only: bool,
) -> Result<Value, String> {
    if keys.len() > 8 || serde_json::to_vec(&keys).map_or(true, |v| v.len() > 25000) {
        return Err("オンライン画像の取得件数が多すぎます。".into());
    }
    let root = state.root.clone();
    let permissions = state.online_permissions.clone();
    let online = state.online.clone();
    let provider = state.provider_state.clone();
    blocking(move || {
        let allowed = permissions.begin(&root, &id)?;
        if !allowed.load(Ordering::Acquire) {
            return Ok(disabled_online(&keys));
        }
        let mut permitted = Vec::new();
        let mut positions = Vec::new();
        let mut output = keys
            .iter()
            .map(|k| no_online_item(k, "missing"))
            .collect::<Vec<_>>();
        {
            let c = storage::connect(&storage::path(&root, &id)?, false)?;
            for (index, key) in keys.iter().enumerate() {
                if online_permissions::known_pair(&c, key)? {
                    permitted.push(key.clone());
                    positions.push(index);
                }
            }
        }
        if !allowed.load(Ordering::Acquire) {
            return Ok(disabled_online(&keys));
        }
        if permitted.is_empty() {
            return Ok(serde_json::json!({"items":output,"pause":online.current_pause()}));
        }
        let response = if cache_only {
            online.lookup_cached(&id, &permitted, &allowed)
        } else {
            // Lock the entire native request lifecycle. No overlap with a
            // manual resume or another request can erase its crash marker.
            let _guard = provider.lock()?;
            if !allowed.load(Ordering::Acquire) {
                return Ok(disabled_online(&keys));
            }
            if online.current_pause().is_none() {
                if provider.save(Some(&provider_state::marker())).is_err() {
                    state_block(&online)?;
                }
            }
            let result = online.lookup(&id, &permitted, &allowed);
            // Save independently of profile cancellation: a provider's global
            // pause must survive even if a client left the page mid-response.
            let current = online.current_pause();
            if provider.save(current.as_ref()).is_err() {
                state_block(&online)?;
            }
            result
        }?;
        if !allowed.load(Ordering::Acquire) {
            return Ok(disabled_online(&keys));
        }
        let received = response["items"]
            .as_array()
            .ok_or("オンライン画像の応答を読み取れません。")?;
        merge_online_items(&mut output, &positions, received)?;
        // Read the shared circuit, not a stale HTTP response, in case a state
        // persistence failure established a safe local pause.
        Ok(serde_json::json!({"items":output,"pause":online.current_pause()}))
    })
    .await
}

#[tauri::command]
async fn online_artwork_lookup(
    id: String,
    keys: Vec<artwork::ArtworkKey>,
    state: State<'_, Atlas>,
) -> Result<Value, String> {
    online_artwork_request(id, keys, state, false).await
}

#[tauri::command]
async fn online_artwork_cached(
    id: String,
    keys: Vec<artwork::ArtworkKey>,
    state: State<'_, Atlas>,
) -> Result<Value, String> {
    online_artwork_request(id, keys, state, true).await
}

#[tauri::command]
fn online_artwork_pause(state: State<'_, Atlas>) -> Option<Value> {
    state.online.current_pause()
}

#[tauri::command]
async fn online_artwork_resume(state: State<'_, Atlas>) -> Result<Option<Value>, String> {
    let online = state.online.clone();
    let provider = state.provider_state.clone();
    blocking(move || {
        let _guard = provider.lock()?;
        let pause = online.resume();
        if provider.save(pause.as_ref()).is_err() {
            state_block(&online)?
        }
        Ok(online.current_pause())
    })
    .await
}

fn merge_online_items(
    output: &mut [Value],
    positions: &[usize],
    items: &[Value],
) -> Result<(), String> {
    if positions.len() != items.len() {
        return Err("オンライン画像の応答件数が一致しません。".into());
    }
    for (&i, item) in positions.iter().zip(items) {
        let target = output
            .get_mut(i)
            .ok_or("オンライン画像の応答位置が不正です。")?;
        if target["key"] != item["key"] {
            return Err("オンライン画像の作品識別情報が一致しません。".into());
        }
        *target = item.clone();
    }
    Ok(())
}
fn artwork_source_url(mbid: &str) -> Result<String, String> {
    if !Uuid::parse_str(mbid).is_ok_and(|id| id.to_string() == mbid) {
        return Err("有効な作品識別IDがありません。".into());
    }
    Ok(format!("https://musicbrainz.org/release-group/{mbid}"))
}

#[tauri::command]
async fn open_artwork_source(mbid: String) -> Result<(), String> {
    let url = artwork_source_url(&mbid)?;
    blocking(move || {
        open::that_detached(url).map_err(|_| "既定ブラウザーを開けませんでした。".into())
    })
    .await
}

/// Prevent two Next processes from sharing the same data directory and consent state.
/// Different portable directories remain independent; never terminate another instance.
fn instance_guard(root: &std::path::Path) -> std::io::Result<std::fs::File> {
    std::fs::create_dir_all(root)?;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join("instance.lock"))?;
    file.try_lock().map_err(std::io::Error::other)?;
    Ok(file)
}
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri::plugin::Builder::<tauri::Wry, ()>::new("local-navigation")
                .on_navigation(|_, u| {
                    let local = matches!(
                        (u.scheme(), u.host_str()),
                        ("tauri", Some("localhost")) | ("http" | "https", Some("tauri.localhost"))
                    );
                    local
                        || (cfg!(debug_assertions)
                            && u.scheme() == "http"
                            && u.host_str() == Some("127.0.0.1")
                            && u.port() == Some(1420))
                })
                .build(),
        )
        .setup(|app| {
            let root = if std::env::args_os().skip(1).any(|a| a == "--portable") {
                std::env::current_exe()?
                    .parent()
                    .ok_or_else(|| std::io::Error::other("Portable folder unavailable"))?
                    .join("ListeningAtlasNext.Data")
            } else {
                app.path().app_local_data_dir()?
            };
            let instance = match instance_guard(&root) {
                Ok(file) => file,
                Err(e) => {
                    rfd::MessageDialog::new().set_title("Listening Atlas Next").set_description(data_messages::STARTUP_WARNING).set_level(rfd::MessageLevel::Warning).show();
                    return Err(Box::new(e));
                }
            };
            let online=Arc::new(online_artwork::OnlineArtwork::new());
            let provider_state=Arc::new(provider_state::ProviderState::new(&root));
            match provider_state.load(){
                Ok(Some(saved)) => {
                    if online.restore_pause(&saved).is_err(){
                        state_block(&online).map_err(std::io::Error::other)?;
                    }
                }
                Ok(None)=>{},
                Err(_)=>state_block(&online).map_err(std::io::Error::other)?,
            }
            app.manage(Atlas {
                root,
                _instance: instance,
                jobs: Default::default(),
                history_updates: Default::default(),
                playlist_updates: Default::default(),
                online,
                online_permissions: Default::default(),
                provider_state,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            online_artwork_enabled,
            set_online_artwork,
            online_artwork_lookup,
            online_artwork_cached,
            online_artwork_pause,
            online_artwork_resume,
            cancel_online_artwork,
            open_artwork_source,
            artwork_lookup,
            pick_artwork,
            remove_artwork,
            profiles,
            create_profile,
            query,
            mark,
            job_status,
            cancel_job,
            pick_and_import,
            history_updates::preview_history_update,
            history_updates::apply_history_update,
            history_updates::discard_history_update,
            playlist_updates::preview_playlist_refresh,
            playlist_updates::apply_playlist_refresh,
            playlist_updates::discard_playlist_refresh,
            exports::save_studio_image,
            exports::save_mix,
            pick_and_refresh_wrapped,
            pick_and_refresh_technical,
            put_wrapped_note,
            remove_wrapped_note,
            open_entity,
            open_wrapped_evidence,
            open_track
        ])
        .run(tauri::generate_context!())
        .expect("Unable to start Listening Atlas Next");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn instance_lock_is_per_storage_directory() {
        let root = std::env::temp_dir().join(format!("atlas-next-instance-{}", Uuid::new_v4()));
        let a = instance_guard(&root.join("a")).unwrap();
        assert!(instance_guard(&root.join("a")).is_err());
        let b = instance_guard(&root.join("b")).unwrap();
        drop(a);
        assert!(instance_guard(&root.join("a")).is_ok());
        drop(b);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn source_link_is_fixed_and_uuid_only() {
        assert_eq!(
            artwork_source_url("00000000-0000-4000-8000-000000000001").unwrap(),
            "https://musicbrainz.org/release-group/00000000-0000-4000-8000-000000000001"
        );
        for url in ["https://example.org", "../x", "javascript:alert(1)"] {
            assert!(artwork_source_url(url).is_err());
        }
    }
    #[test]
    fn online_response_keeps_input_positions_and_verifies_keys() {
        let mut out = vec![
            serde_json::json!({"key":{"album":"A"},"status":"missing"}),
            serde_json::json!({"key":{"album":"B"},"status":"missing"}),
        ];
        let received = vec![serde_json::json!({"key":{"album":"B"},"status":"found"})];
        merge_online_items(&mut out, &[1], &received).unwrap();
        assert_eq!(out[0]["status"], "missing");
        assert_eq!(out[1]["status"], "found");
        assert!(merge_online_items(&mut out, &[0], &received).is_err());
    }
    #[test]
    fn only_public_wrapped_evidence_urls() {
        assert_eq!(
            wrapped_evidence_url("club").unwrap(),
            "https://newsroom.spotify.com/2025-wrapped/"
        );
        assert_eq!(
            wrapped_evidence_url("role").unwrap(),
            "https://newsroom.spotify.com/2025-12-03/wrapped-clubs-overview/"
        );
        for bad in [
            "",
            "https://example.invalid",
            "spotify:track:AAAAAAAAAAAAAAAAAAAAAA",
            "club/path",
        ] {
            assert!(wrapped_evidence_url(bad).is_err())
        }
    }
    #[test]
    fn only_entity_links() {
        let key = "AAAAAAAAAAAAAAAAAAAAAA";
        for kind in ["track", "artist", "album"] {
            assert_eq!(
                entity_url(&format!("spotify:{kind}:{key}")).unwrap(),
                format!("https://open.spotify.com/{kind}/{key}")
            );
        }
        for invalid in [
            key,
            "spotify:concept:AAAAAAAAAAAAAAAAAAAAAA",
            "spotify:track:AAAAAAAAAAAAAAAAAAAAAA?x",
            "spotify:album:AAAAAAAAAAAAAAAAAAAAAA:xxx",
            "https://open.spotify.com/track/AAAAAAAAAAAAAAAAAAAAAA",
        ] {
            assert!(entity_url(invalid).is_err());
        }
    }
    #[test]
    fn only_track_links() {
        let id = "AAAAAAAAAAAAAAAAAAAAAA";
        assert_eq!(track_url(id), track_url(&format!("spotify:track:{id}")));
        for s in [
            "",
            "javascript:alert(1)",
            "https://example.org",
            "../../../../bad",
            "spotify:album:AAAAAAAAAAAAAAAAAAAAAA",
        ] {
            assert!(track_url(s).is_err())
        }
    }
}

#[cfg(test)]
mod local_verify;
