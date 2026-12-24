//! Refresh only official Wrapped rows for explicitly selected years. Older
//! profiles need not discard/reimport their playback history, marks, artwork,
//! recommendations or private supplementary labels.
use super::{archive, check, normalize, sql, R};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs::File, io::Read, path::Path, sync::atomic::AtomicBool};

const MAX_WRAPPED: u64 = 4 * 1024 * 1024;
fn bad() -> String {
    "SpotifyのWrappedYYYY.json、または通常データZIPを選んでください。既存データは変更していません。"
        .into()
}
fn year(name: &str) -> Option<i64> {
    normalize::wrapped_year(name.strip_suffix(".json")?)
}
fn add(
    c: &Connection,
    name: &str,
    b: &[u8],
    cancel: &AtomicBool,
    years: &mut BTreeSet<i64>,
) -> R<()> {
    check(cancel)?;
    let y = year(name).ok_or_else(bad)?;
    if !years.insert(y) || b.len() as u64 > MAX_WRAPPED {
        return Err(bad());
    }
    sql(c.execute("DELETE FROM wrapped WHERE year=?", [y]))?;
    let b = b.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(b);
    let cx = normalize::Input {
        db: c,
        kind: "account",
        name,
        cancel,
    };
    normalize::consume(&cx, b, &mut 0, &mut 0)?;
    if !sql(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM wrapped WHERE year=?)",
        [y],
        |r| r.get::<_, bool>(0),
    ))? {
        return Err(bad());
    }
    Ok(())
}
pub(crate) fn refresh_wrapped(c: &mut Connection, path: &Path, cancel: &AtomicBool) -> R<Value> {
    check(cancel)?;
    let meta = std::fs::symlink_metadata(path).map_err(|_| bad())?;
    if !meta.is_file() {
        return Err(bad());
    }
    let name = path.file_name().and_then(|s| s.to_str()).ok_or_else(bad)?;
    let tx = sql(c.transaction())?;
    super::init(&tx)?;
    let mut years = BTreeSet::new();
    if year(name).is_some() {
        if meta.len() > MAX_WRAPPED {
            return Err(bad());
        }
        let mut f = File::open(path).map_err(|_| bad())?;
        let mut b = Vec::new();
        let mut buf = [0; 32768];
        loop {
            check(cancel)?;
            let n = f.read(&mut buf).map_err(|_| bad())?;
            if n == 0 {
                break;
            }
            if b.len() + n > MAX_WRAPPED as usize {
                return Err(bad());
            }
            b.extend_from_slice(&buf[..n])
        }
        add(&tx, name, &b, cancel, &mut years)?;
    } else if name.to_ascii_lowercase().ends_with(".zip") {
        let a = archive::open(path, cancel)?;
        if a.kind != "account" {
            return Err(bad());
        }
        let total = a.size;
        let mut zip = a.zip;
        let mut done = 0;
        for (i, m) in a.entries.iter().enumerate() {
            check(cancel)?;
            let mut entry = zip.by_index(i).map_err(|_| archive::invalid())?;
            let base = m.name.rsplit('/').next().unwrap_or("");
            if year(base).is_some() && entry.size() > MAX_WRAPPED {
                return Err(bad());
            }
            // Reuse the complete bounded archive reader and validate CRC for every
            // member. No files are extracted. Only Wrapped JSON is normalized.
            let b = archive::read(&mut entry, m, &mut done, total, &mut |_, _, _| {}, cancel)?;
            if !m.dir && year(base).is_some() {
                add(&tx, base, &b, cancel, &mut years)?
            }
        }
    } else {
        return Err(bad());
    }
    if years.is_empty() {
        return Err(bad());
    }
    check(cancel)?;
    sql(tx.commit())?;
    Ok(json!({"years":years.into_iter().collect::<Vec<_>>()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        io::Write,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static S: AtomicU64 = AtomicU64::new(0);
    struct Folder(PathBuf);
    impl Folder {
        fn new() -> Self {
            let p = std::env::temp_dir().join(format!(
                "atlas-wrap-refresh-test-{}-{}",
                std::process::id(),
                S.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            for n in ["Wrapped2025.json", "Wrapped2026.json", "account.zip"] {
                let _ = fs::remove_file(self.0.join(n));
            }
            let _ = fs::remove_dir(&self.0);
        }
    }
    const GOOD: &str = r#"{"topGenres":{"topGenres":["spotify:concept:AAAAAAAAAAAAAAAAAAAAAA"]},"clubs":{"userClub":"Synthetic code","role":"Synthetic role"},"listeningAge":{"listeningAge":42},"topArtistRace":{"topArtists":[{"artistUri":"spotify:artist:BBBBBBBBBBBBBBBBBBBBBB","monthsStats":[{"month":"JANUARY","rank":2}]}]}}"#;
    #[test]
    fn refresh_keeps_existing_profile_and_rejects_invalid_or_cancelled() {
        let dir = Folder::new();
        let p = dir.0.join("Wrapped2025.json");
        fs::write(&p, GOOD).unwrap();
        let mut c = Connection::open_in_memory().unwrap();
        super::super::init(&c).unwrap();
        c.execute_batch("INSERT INTO wrapped VALUES(2024,'total_ms',NULL,NULL,NULL,10),(2025,'total_ms',NULL,NULL,NULL,99); INSERT INTO sources VALUES('extended'); INSERT INTO plays(source,ts,ms,media) VALUES('extended',1735690000,1000,'music'); CREATE TABLE marks(key TEXT);INSERT INTO marks VALUES('test');").unwrap();
        super::super::wrapped_notes::put(
            &c,
            2025,
            "top_genre",
            1,
            "Synthetic confirmed label",
            None,
            None,
        )
        .unwrap();
        let f = AtomicBool::new(false);
        assert_eq!(
            refresh_wrapped(&mut c, &p, &f).unwrap()["years"],
            json!([2025])
        );
        assert_eq!(
            c.query_row("SELECT count(*) FROM history", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            c.query_row("SELECT count(*) FROM marks", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            c.query_row("SELECT value FROM wrapped WHERE year=2024", [], |r| r
                .get::<_, f64>(0))
                .unwrap(),
            10.0
        );
        assert_eq!(c.query_row("SELECT count(*) FROM wrapped WHERE year=2025 AND metric='top_genre' AND uri LIKE 'spotify:concept:%' AND label IS NULL",[],|r|r.get::<_,i64>(0)).unwrap(),1);
        let count = c
            .query_row("SELECT count(*) FROM wrapped", [], |r| r.get::<_, i64>(0))
            .unwrap();
        assert_eq!(
            super::super::wrapped_notes::read(&c, 2025).unwrap()[0]["label"],
            "Synthetic confirmed label"
        );
        fs::write(&p, "{").unwrap();
        assert!(refresh_wrapped(&mut c, &p, &f).is_err());
        fs::write(&p, GOOD).unwrap();
        f.store(true, Ordering::Release);
        assert!(refresh_wrapped(&mut c, &p, &f).is_err());
        assert_eq!(
            c.query_row("SELECT count(*) FROM wrapped", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            count
        );
    }
    #[test]
    fn account_zip_only_touches_wrapped_rows() {
        let d = Folder::new();
        let p = d.0.join("account.zip");
        let mut z = zip::ZipWriter::new(File::create(&p).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("Spotify Account Data/Wrapped2025.json", o)
            .unwrap();
        z.write_all(GOOD.as_bytes()).unwrap();
        z.start_file("Spotify Account Data/StreamingHistory_music_0.json", o)
            .unwrap();
        z.write_all(b"[]").unwrap();
        z.finish().unwrap();
        let mut c = Connection::open_in_memory().unwrap();
        super::super::init(&c).unwrap();
        assert_eq!(
            refresh_wrapped(&mut c, &p, &AtomicBool::new(false)).unwrap()["years"],
            json!([2025])
        );
        assert_eq!(
            c.query_row("SELECT count(*) FROM sources", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
}
