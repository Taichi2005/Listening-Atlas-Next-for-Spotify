//! Read-only, local queries. Raw events stay in SQLite; the UI receives one bounded page.
use rusqlite::Connection;
use serde_json::Value;

mod artwork_keys;
mod coverage;
mod day_detail;
mod discovery;
mod habits;
mod time_machine;
mod retention;
mod mix;
mod listening;
mod technical;

pub fn query(c: &Connection, view: &str, opts: &Value) -> Result<Value, String> {
    if !(opts.is_object() || opts.is_null()) {
        return Err("条件はオブジェクトで指定してください。".to_string());
    }
    let mut result = match view {
        "habits" => habits::query(c, opts),
        "day_detail" => day_detail::query(c, opts),
        "time_machine" => time_machine::query(c, opts),
        "retention" => retention::query(c, opts),
        "mix" => mix::query(c, opts),
        "technical" => technical::query(c, opts),
        "coverage" => coverage::query(c, opts),
        "discovery" => discovery::query(c, opts),
        "timeline" | "overview" | "history" | "rankings" | "library" | "playlists" | "wrapped"
        | "year_review" | "play_detail" | "track_detail" | "artist_detail" | "album_detail" => {
            listening::query(c, view, opts)
        }
        _ => Err("対応していない分析画面です。".into()),
    }?;
    // Artwork identities are additive to the read model, never part of an analysis grouping key.
    listening::augment(c, view, opts, &mut result)?;
    artwork_keys::attach(c, view, opts, &mut result)?;
    Ok(result)
}
