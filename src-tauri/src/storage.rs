use crate::ingest;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use uuid::Uuid;

#[derive(Clone, Serialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
}
fn db_error(_: rusqlite::Error) -> String {
    "保存領域を開けません。空き容量と書き込み権限を確認してください。".into()
}
fn checked_id(id: &str) -> Result<(), String> {
    if Uuid::parse_str(id)
        .map(|x| x.to_string() == id)
        .unwrap_or(false)
    {
        Ok(())
    } else {
        Err("不正なプロフィールIDです。".into())
    }
}
fn registry(root: &Path) -> Result<Connection, String> {
    fs::create_dir_all(root.join("profiles")).map_err(|_| "保存先を作成できません。")?;
    let c = Connection::open(root.join("index.sqlite3")).map_err(db_error)?;
    c.busy_timeout(Duration::from_secs(8)).map_err(db_error)?;
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS profiles(id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE);",
    )
    .map_err(db_error)?;
    Ok(c)
}
pub fn profiles(root: &Path) -> Result<Vec<Profile>, String> {
    let c = registry(root)?;
    let mut s = c
        .prepare("SELECT id,name FROM profiles ORDER BY rowid")
        .map_err(db_error)?;
    let rows = s
        .query_map([], |r| {
            Ok(Profile {
                id: r.get(0)?,
                name: r.get(1)?,
            })
        })
        .map_err(db_error)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(db_error)
}
pub fn create(root: &Path, name: &str) -> Result<Profile, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
        return Err("プロフィール名は1〜64文字で入力してください。".into());
    }
    let mut c = registry(root)?;
    let tx = c
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(db_error)?;
    if tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM profiles WHERE name=?1)",
            [name],
            |r| r.get::<_, bool>(0),
        )
        .map_err(db_error)?
    {
        return Err("そのプロフィール名は既に使われています。".into());
    }
    let id = Uuid::new_v4().to_string();
    let file = root.join("profiles").join(format!("{id}.sqlite3"));
    let result = (|| {
        let conn = Connection::open(&file).map_err(db_error)?;
        conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS marks(key TEXT PRIMARY KEY);").map_err(db_error)?;
        ingest::init(&conn)?;
        crate::artwork::init(&conn)?;
        tx.execute(
            "INSERT INTO profiles(id,name) VALUES(?1,?2)",
            params![id, name],
        )
        .map_err(db_error)?;
        tx.commit().map_err(db_error)
    })();
    if let Err(e) = result {
        let _ = fs::remove_file(&file);
        return Err(e);
    }
    Ok(Profile {
        id,
        name: name.to_string(),
    })
}
pub fn path(root: &Path, id: &str) -> Result<PathBuf, String> {
    checked_id(id)?;
    let c = registry(root)?;
    let known = c
        .query_row("SELECT 1 FROM profiles WHERE id=?1", [id], |r| {
            r.get::<_, u8>(0)
        })
        .optional()
        .map_err(db_error)?
        .is_some();
    if !known {
        return Err("プロフィールが見つかりません。".into());
    }
    let p = root.join("profiles").join(format!("{id}.sqlite3"));
    if !p.is_file() {
        return Err("このプロフィールのデータベースが見つかりません。".into());
    }
    Ok(p)
}
pub fn connect(p: &Path, write: bool) -> Result<Connection, String> {
    let flag = if write {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let c =
        Connection::open_with_flags(p, flag | OpenFlags::SQLITE_OPEN_NO_MUTEX).map_err(db_error)?;
    c.busy_timeout(Duration::from_secs(8)).map_err(db_error)?;
    c.execute_batch("PRAGMA foreign_keys=ON; PRAGMA trusted_schema=OFF;")
        .map_err(db_error)?;
    Ok(c)
}
pub fn mark(c: &Connection, key: &str, value: bool) -> Result<(), String> {
    if !key
        .strip_prefix("spotify:track:")
        .is_some_and(|x| x.len() == 22 && x.bytes().all(|b| b.is_ascii_alphanumeric()))
    {
        return Err("印を付ける項目が不正です。".into());
    }
    if value {
        c.execute("INSERT OR IGNORE INTO marks(key) VALUES(?1)", [key])
    } else {
        c.execute("DELETE FROM marks WHERE key=?1", [key])
    }
    .map_err(db_error)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinct_profiles_and_marks() {
        let root = std::env::temp_dir().join(format!("atlas-next-test-{}", Uuid::new_v4()));
        let a = create(&root, "A").unwrap();
        let b = create(&root, "B").unwrap();
        assert!(create(&root, " A ").is_err());
        assert!(path(&root, "../../x").is_err());
        let ca = connect(&path(&root, &a.id).unwrap(), true).unwrap();
        let cb = connect(&path(&root, &b.id).unwrap(), false).unwrap();
        mark(&ca, "spotify:track:AAAAAAAAAAAAAAAAAAAAAA", true).unwrap();
        mark(&ca, "spotify:track:AAAAAAAAAAAAAAAAAAAAAA", true).unwrap();
        assert!(mark(&ca, "free text", true).is_err());
        let count = |c: &Connection| {
            c.query_row("SELECT count(*) FROM marks", [], |r| r.get::<_, i64>(0))
                .unwrap()
        };
        assert_eq!(count(&ca), 1);
        assert_eq!(count(&cb), 0);
        mark(&ca, "spotify:track:AAAAAAAAAAAAAAAAAAAAAA", false).unwrap();
        assert_eq!(count(&ca), 0);
        drop(ca);
        drop(cb);
        std::fs::remove_dir_all(root).unwrap();
    }
}
