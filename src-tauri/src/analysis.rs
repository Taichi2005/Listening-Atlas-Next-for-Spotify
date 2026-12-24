//! Read-only, local queries. Raw events stay in SQLite; the UI receives one bounded page.
use rusqlite::Connection;
use serde_json::Value;

mod discovery;
mod listening;
mod technical;

pub fn query(c: &Connection, view: &str, opts: &Value) -> Result<Value, String> {
    if !(opts.is_object() || opts.is_null()) {
        return Err("条件はオブジェクトで指定してください。".to_string());
    }
    match view {
        "technical" => technical::query(c, opts),
        "discovery" => discovery::query(c, opts),
        "overview" | "history" | "rankings" | "library" | "playlists" | "wrapped" => {
            listening::query(c, view, opts)
        }
        _ => Err("対応していない分析画面です。".into()),
    }
}
