mod analysis;
mod ingest;
mod storage;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
}
struct Entry {
    profile: String,
    cancel: Arc<AtomicBool>,
    info: Job,
}
type Jobs = Arc<Mutex<VecDeque<Entry>>>;
struct Atlas {
    root: PathBuf,
    jobs: Jobs,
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
        e.info.label = "キャンセルしています…".into()
    }
    Ok(())
}
#[tauri::command]
async fn pick_and_import(id: String, state: State<'_, Atlas>) -> Result<Option<String>, String> {
    let root = state.root.clone();
    let profile = id.clone();
    let db = blocking(move || storage::path(&root, &profile)).await?;
    let chosen = rfd::AsyncFileDialog::new()
        .set_title("SpotifyのエクスポートZIPを選択（最大3個）")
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
                error: None,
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
                        e.info.label = label.chars().take(160).collect()
                    }
                }
            }
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut c = storage::connect(&db, true)?;
            ingest::import(&mut c, &paths, &mut progress, &flag)
        }))
        .unwrap_or_else(|_| Err("取込処理が中断されました。".into()));
        if let Ok(mut list) = jobs.lock() {
            if let Some(e) = list.iter_mut().find(|e| e.info.id == key) {
                match result {
                    Ok(value) => {
                        e.info.phase = "done".into();
                        e.info.label = "取込が完了しました".into();
                        e.info.result = Some(value)
                    }
                    Err(_) if flag.load(Ordering::Acquire) => {
                        e.info.phase = "cancelled".into();
                        e.info.label = "取込をキャンセルしました".into()
                    }
                    Err(error) => {
                        e.info.phase = "error".into();
                        e.info.label = "取込できませんでした".into();
                        e.info.error = Some(error)
                    }
                }
            }
        }
    });
    Ok(Some(job))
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
            app.manage(Atlas {
                root,
                jobs: Default::default(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            profiles,
            create_profile,
            query,
            mark,
            job_status,
            cancel_job,
            pick_and_import,
            open_track
        ])
        .run(tauri::generate_context!())
        .expect("Unable to start Listening Atlas Next");
}
#[cfg(test)]
mod tests {
    use super::*;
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
