//! Explicit, profile-local permission and request generations for online jacket lookup.
use crate::{artwork::ArtworkKey, storage};
use rusqlite::{params, Connection};
use std::{
    collections::HashMap,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

struct Permission {
    enabled: bool,
    active: Arc<AtomicBool>,
}
#[derive(Default)]
pub struct OnlinePermissions(Mutex<HashMap<String, Permission>>);
fn error() -> String {
    "オンライン画像の設定を読み書きできません。".into()
}

fn read(c: &Connection) -> Result<bool, String> {
    let has_table: bool = c.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='online_artwork_preference')",
        [], |r| r.get(0)
    ).map_err(|_|error())?;
    if !has_table {
        return Ok(false);
    }
    c.query_row(
        "SELECT EXISTS(SELECT 1 FROM online_artwork_preference WHERE singleton=1 AND enabled=1)",
        [],
        |r| r.get(0),
    )
    .map_err(|_| error())
}

fn write(c: &mut Connection, enabled: bool) -> Result<(), String> {
    let t = c.transaction().map_err(|_| error())?;
    t.execute_batch("CREATE TABLE IF NOT EXISTS online_artwork_preference(
        singleton INTEGER PRIMARY KEY CHECK(singleton=1), enabled INTEGER NOT NULL CHECK(enabled IN(0,1))
    );").map_err(|_|error())?;
    t.execute(
        "INSERT INTO online_artwork_preference(singleton,enabled) VALUES(1,?1) ON CONFLICT(singleton) DO UPDATE SET enabled=excluded.enabled",
        [enabled]
    ).map_err(|_|error())?;
    t.commit().map_err(|_| error())
}

impl OnlinePermissions {
    fn ensure<'a>(
        book: &'a mut HashMap<String, Permission>,
        root: &Path,
        id: &str,
    ) -> Result<&'a mut Permission, String> {
        use std::collections::hash_map::Entry;
        match book.entry(id.to_owned()) {
            Entry::Occupied(e) => Ok(e.into_mut()),
            Entry::Vacant(e) => {
                let path = storage::path(root, id)?;
                let c = storage::connect(&path, false)?;
                let enabled = read(&c)?;
                Ok(e.insert(Permission {
                    enabled,
                    active: Arc::new(AtomicBool::new(false)),
                }))
            }
        }
    }

    pub fn enabled(&self, root: &Path, id: &str) -> Result<bool, String> {
        let mut book = self.0.lock().map_err(|_| error())?;
        Ok(Self::ensure(&mut book, root, id)?.enabled)
    }

    pub fn set(&self, root: &Path, id: &str, enabled: bool) -> Result<(), String> {
        let mut book = self.0.lock().map_err(|_| error())?;
        let p = Self::ensure(&mut book, root, id)?;
        // A revoke or another enable never reactivates an older request's flag.
        p.active.store(false, Ordering::Release);
        p.enabled = false;
        let path = storage::path(root, id)?;
        let mut c = storage::connect(&path, true)?;
        write(&mut c, enabled)?;
        p.enabled = enabled;
        Ok(())
    }

    pub fn begin(&self, root: &Path, id: &str) -> Result<Arc<AtomicBool>, String> {
        let mut book = self.0.lock().map_err(|_| error())?;
        let p = Self::ensure(&mut book, root, id)?;
        p.active.store(false, Ordering::Release);
        let c = storage::connect(&storage::path(root, id)?, false)?;
        p.enabled = p.enabled && read(&c)?;
        p.active = Arc::new(AtomicBool::new(p.enabled));
        Ok(p.active.clone())
    }

    pub fn cancel(&self, id: &str) -> Result<(), String> {
        if let Some(p) = self.0.lock().map_err(|_| error())?.get(id) {
            p.active.store(false, Ordering::Release);
        }
        Ok(())
    }
}

/// Verify only an explicit, known album/artist pair can be sent.
/// A URI alone, an artist guess, or an arbitrary JS string is never sent to the providers.
pub fn known_pair(c: &Connection, key: &ArtworkKey) -> Result<bool, String> {
    let (Some(a), Some(b)) = (&key.artist, &key.album) else {
        return Ok(false);
    };
    let (artist, album) = (a.trim(), b.trim());
    if [artist, album]
        .iter()
        .any(|s| s.is_empty() || s.chars().count() > 240 || s.chars().any(char::is_control))
    {
        return Ok(false);
    }
    if crate::artwork::album_name_ambiguous(c, artist, album)? {
        return Ok(false);
    }
    c.query_row(
        "SELECT EXISTS(
          SELECT 1 FROM plays WHERE media='music' AND trim(artist)=?1 AND trim(album)=?2
          UNION ALL SELECT 1 FROM saved WHERE kind IN('track','album') AND trim(artist)=?1 AND trim(album)=?2
          UNION ALL SELECT 1 FROM playlist_items WHERE uri GLOB 'spotify:track:*' AND trim(artist)=?1 AND trim(album)=?2
        )",
        params![artist,album],|r|r.get(0)
    ).map_err(|_|error())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;
    #[test]
    fn default_off_explicit_enable_revocation_and_profile_separation() {
        let root = std::env::temp_dir().join(format!("atlas-online-permission-{}", Uuid::new_v4()));
        let a = storage::create(&root, "Synthetic A").unwrap();
        let b = storage::create(&root, "Synthetic B").unwrap();
        let book = OnlinePermissions::default();
        assert!(!book.enabled(&root, &a.id).unwrap());
        assert!(!book.begin(&root, &a.id).unwrap().load(Ordering::Acquire));
        book.set(&root, &a.id, true).unwrap();
        let one = book.begin(&root, &a.id).unwrap();
        assert!(one.load(Ordering::Acquire));
        assert!(!book.enabled(&root, &b.id).unwrap());
        assert!(OnlinePermissions::default().enabled(&root, &a.id).unwrap());
        let two = book.begin(&root, &a.id).unwrap();
        assert!(!one.load(Ordering::Acquire));
        assert!(two.load(Ordering::Acquire));
        book.cancel(&a.id).unwrap();
        assert!(!two.load(Ordering::Acquire));
        assert!(book.enabled(&root, &a.id).unwrap());
        let three = book.begin(&root, &a.id).unwrap();
        book.set(&root, &a.id, false).unwrap();
        assert!(!three.load(Ordering::Acquire));
        assert!(!OnlinePermissions::default().enabled(&root, &a.id).unwrap());
        book.set(&root, &a.id, true).unwrap();
        assert!(!three.load(Ordering::Acquire));
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn arbitrary_and_uri_only_pairs_are_rejected() {
        let c = Connection::open_in_memory().unwrap();
        crate::ingest::init(&c).unwrap();
        let k = ArtworkKey {
            artist: Some("Fixture Artist".into()),
            album: Some("Fixture Album".into()),
            track: None,
        };
        assert!(!known_pair(&c, &k).unwrap());
        c.execute(
            "INSERT INTO plays(source,ts,media,artist,album) VALUES('extended',1,'music',?1,?2)",
            ["Fixture Artist", "Fixture Album"],
        )
        .unwrap();
        assert!(known_pair(&c, &k).unwrap());
        let missing = ArtworkKey {
            artist: None,
            album: Some("spotify:album:AAAAAAAAAAAAAAAAAAAAAA".into()),
            track: None,
        };
        assert!(!known_pair(&c, &missing).unwrap());
    }
}
