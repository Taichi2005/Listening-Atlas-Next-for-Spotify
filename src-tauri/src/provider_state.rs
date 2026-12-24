//! Persist only the provider circuit, never profile data or jacket images.
//! An in-flight marker makes a crash before an HTTP outcome fail closed.
use serde_json::{json, Value};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};
use uuid::Uuid;

const LIMIT: usize = 2048;
const MAX_JS_DATE: i64 = 8_640_000_000_000_000;
const NAME: &str = "online-provider-pause.json";

fn state_error() -> String {
    "オンライン画像の取得状態を保存できません。".into()
}

/// A local-only failure marker. No fabricated HTTP result is reported.
pub fn marker() -> Value {
    json!({
        "provider":"musicbrainz",
        "kind":"state_error",
        "httpStatus":null,
        "zone":"unknown",
        "retryAt":chrono::Utc::now().timestamp_millis().max(0).saturating_add(60_000).min(MAX_JS_DATE)
    })
}

fn valid(value: &Value) -> bool {
    if value.is_null() {
        return true;
    }
    let Some(obj) = value.as_object() else {
        return false;
    };
    if obj.len() != 5
        || !["provider", "kind", "httpStatus", "zone", "retryAt"]
            .iter()
            .all(|k| obj.contains_key(*k))
    {
        return false;
    }
    let provider = value["provider"].as_str();
    let kind = value["kind"].as_str();
    let zone = value["zone"].as_str();
    let status = value["httpStatus"].as_u64();
    let status_ok =
        value["httpStatus"].is_null() || status.is_some_and(|s| (100..=599).contains(&s));
    matches!(provider, Some("musicbrainz" | "coverart"))
        && matches!(
            kind,
            Some(
                "rate_limited" | "unavailable" | "timeout" | "connection" | "http" | "state_error"
            )
        )
        && matches!(zone, Some("global" | "ip" | "user_agent" | "unknown"))
        && status_ok
        && (kind != Some("state_error") || (status.is_none() && zone == Some("unknown")))
        && value["retryAt"]
            .as_i64()
            .is_some_and(|n| (0..=MAX_JS_DATE).contains(&n))
}

pub struct ProviderState {
    file: PathBuf,
    gate: Mutex<()>,
}
impl ProviderState {
    pub fn new(root: &Path) -> Self {
        Self {
            file: root.join(NAME),
            gate: Mutex::new(()),
        }
    }
    /// Serialize native lookup lifecycles and explicit restart; never locks
    /// consent cancellation or the UI's read-only cached lookup.
    pub fn lock(&self) -> Result<MutexGuard<'_, ()>, String> {
        self.gate.lock().map_err(|_| state_error())
    }
    pub fn load(&self) -> Result<Option<Value>, String> {
        let meta = match fs::symlink_metadata(&self.file) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(state_error()),
        };
        if !meta.is_file() || meta.len() > LIMIT as u64 {
            return Err(state_error());
        }
        let f = File::open(&self.file).map_err(|_| state_error())?;
        let mut bytes = Vec::new();
        f.take((LIMIT + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|_| state_error())?;
        if bytes.len() > LIMIT {
            return Err(state_error());
        }
        let v: Value = serde_json::from_slice(&bytes).map_err(|_| state_error())?;
        if !valid(&v) {
            return Err(state_error());
        }
        Ok((!v.is_null()).then_some(v))
    }
    /// Atomically replace a small fixed-schema JSON file in the same directory.
    /// Never follow a user-provided filename or write inside an existing profile.
    pub fn save(&self, pause: Option<&Value>) -> Result<(), String> {
        let v = pause.unwrap_or(&Value::Null);
        if !valid(v) {
            return Err(state_error());
        }
        let bytes = serde_json::to_vec(v).map_err(|_| state_error())?;
        if bytes.len() > LIMIT {
            return Err(state_error());
        }
        let parent = self.file.parent().ok_or_else(state_error)?;
        let tmp = parent.join(format!(".online-provider-{}.tmp", Uuid::new_v4()));
        let result = (|| {
            let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
            f.write_all(&bytes)?;
            f.sync_all()?;
            drop(f);
            fs::rename(&tmp, &self.file)?;
            #[cfg(unix)]
            File::open(parent)?.sync_all()?;
            Ok::<_, std::io::Error>(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result.map_err(|_| state_error())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restart_state_is_atomic_and_bounded() {
        let root = std::env::temp_dir().join(format!("atlas-provider-state-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        let a = ProviderState::new(&root);
        assert!(a.load().unwrap().is_none());
        let pause = json!({"provider":"musicbrainz","kind":"rate_limited","httpStatus":503,"zone":"global","retryAt":1});
        a.save(Some(&pause)).unwrap();
        assert_eq!(
            ProviderState::new(&root).load().unwrap(),
            Some(pause.clone())
        );
        assert!(a
            .save(Some(&json!({"url":"https://example.invalid"})))
            .is_err());
        assert_eq!(a.load().unwrap(), Some(pause));
        a.save(None).unwrap();
        assert!(a.load().unwrap().is_none());
        fs::write(root.join(NAME), b"not-json").unwrap();
        assert!(a.load().is_err());
        a.save(Some(&marker())).unwrap();
        assert_eq!(
            ProviderState::new(&root).load().unwrap().unwrap()["kind"],
            "state_error"
        );
        fs::write(root.join(NAME), vec![b' '; LIMIT + 1]).unwrap();
        assert!(a.load().is_err());
        a.save(None).unwrap();
        assert!(a.load().unwrap().is_none());
        fs::remove_dir_all(root).unwrap();
    }
}
