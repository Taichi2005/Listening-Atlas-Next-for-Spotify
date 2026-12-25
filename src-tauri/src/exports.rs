//! Explicit, local-only exports. A native save picker is the only path input.
use crate::{analysis, artwork, blocking, storage, Atlas};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::{collections::HashSet, fs, io::Write, path::Path};
use tauri::State;

const INVALID: &str = "data.error.exportInvalid";
const SAVE: &str = "data.error.exportSave";
const EXISTS: &str = "data.error.exportExists";
const CHANGED: &str = "data.error.mixChanged";
const PNG_LIMIT: usize = 8 * 1024 * 1024;

fn png(data_url: &str) -> Result<Vec<u8>, String> {
    let raw = data_url
        .strip_prefix("data:image/png;base64,")
        .ok_or(INVALID)?;
    if raw.len() > PNG_LIMIT.div_ceil(3) * 4 || raw.is_empty() {
        return Err(INVALID.into());
    }
    let bytes = STANDARD.decode(raw).map_err(|_| INVALID)?;
    if bytes.len() > PNG_LIMIT {
        return Err(INVALID.into());
    }
    artwork::sanitize_studio_png(&bytes).map_err(|_| INVALID.into())
}

fn track_uri(s: &str) -> bool {
    s.strip_prefix("spotify:track:")
        .is_some_and(|k| k.len() == 22 && k.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// A quoted CSV field is not sufficient to prevent spreadsheet formula
/// execution. Disable formula-like text including leading whitespace/control
/// characters. Literal non-formula titles are unchanged, including Unicode.
fn csv_text(s: &str) -> String {
    let trimmed = s.trim_start_matches(|c: char| {
        c.is_whitespace()
            || c.is_control()
            || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200c}' | '\u{200d}')
    });
    let risky = s.starts_with(['\t', '\r', '\n'])
        || trimmed.starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠']);
    let prefix = if risky { "'" } else { "" };
    format!("\"{prefix}{}\"", s.replace('"', "\"\""))
}

fn make_mix(result: &Value, expected: &[String], format: &str) -> Result<Vec<u8>, String> {
    let rows = result["rows"].as_array().ok_or(INVALID)?;
    if expected.is_empty() || expected.len() > 100 || rows.len() != expected.len() {
        return Err(CHANGED.into());
    }
    let mut unique = HashSet::new();
    if !expected
        .iter()
        .all(|u| track_uri(u) && unique.insert(u.as_str()))
        || !rows
            .iter()
            .zip(expected)
            .all(|(r, u)| r["uri"].as_str() == Some(u))
    {
        return Err(CHANGED.into());
    }
    let mut out = String::new();
    match format {
        "uris" => {
            for uri in expected {
                out.push_str(uri);
                out.push('\n');
            }
        }
        "csv" => {
            // UTF-8 BOM and RFC4180 quoted fields for common spreadsheet apps.
            out.push_str("\u{feff}position,uri,title,artist,album,bucket\r\n");
            for (i, r) in rows.iter().enumerate() {
                let bucket = r["bucket"].as_str().ok_or(INVALID)?;
                if !matches!(bucket, "familiar" | "new" | "rediscovery") {
                    return Err(INVALID.into());
                }
                let mut fields = vec![(i + 1).to_string(), csv_text(&expected[i])];
                for k in ["title", "artist", "album"] {
                    let s = r[k].as_str().unwrap_or("");
                    if s.len() > 16384 {
                        return Err(INVALID.into());
                    }
                    fields.push(csv_text(s));
                }
                fields.push(csv_text(bucket));
                out.push_str(&fields.join(","));
                out.push_str("\r\n");
            }
        }
        _ => return Err(INVALID.into()),
    }
    if out.len() > 8 * 1024 * 1024 {
        return Err(INVALID.into());
    }
    Ok(out.into_bytes())
}

/// No overwrite, including symlinks and races. A private same-directory
/// temporary file is synced, then published via persist_noclobber.
fn write_new(path: &Path, root: &Path, extension: &str, bytes: &[u8]) -> Result<(), String> {
    if !path
        .extension()
        .and_then(|v| v.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case(extension))
    {
        return Err(INVALID.into());
    }
    let parent = path.parent().ok_or(SAVE)?;
    let parent = fs::canonicalize(parent).map_err(|_| SAVE)?;
    let root = fs::canonicalize(root).map_err(|_| SAVE)?;
    if parent.starts_with(&root) {
        // Profiles, stop-state, source ZIPs and existing backups must never
        // become an export target. Use a distinct user-selected folder.
        return Err(SAVE.into());
    }
    let name = path.file_name().ok_or(INVALID)?;
    // Disallow Windows alternate streams and hidden, ambiguous file names.
    let name_str = name.to_str().ok_or(INVALID)?;
    if name_str.starts_with('.') || name_str.contains(':') || name_str.chars().any(char::is_control)
    {
        return Err(INVALID.into());
    }
    let target = parent.join(name);
    match fs::symlink_metadata(&target) {
        Ok(_) => return Err(EXISTS.into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(SAVE.into()),
    }
    let mut tmp = tempfile::NamedTempFile::new_in(&parent).map_err(|_| SAVE)?;
    tmp.write_all(bytes).map_err(|_| SAVE)?;
    tmp.as_file().sync_all().map_err(|_| SAVE)?;
    tmp.persist_noclobber(&target).map_err(|e| {
        if e.error.kind() == std::io::ErrorKind::AlreadyExists {
            EXISTS.to_owned()
        } else {
            SAVE.to_owned()
        }
    })?;
    Ok(())
}

fn title(locale: Option<&str>, mix: bool) -> &'static str {
    match (locale, mix) {
        (Some("en"), true) => "Save the generated mix list",
        (Some("zh-CN"), true) => "保存生成的混合歌单列表",
        (Some("zh-TW"), true) => "儲存產生的混合歌單清單",
        (Some("ko"), true) => "생성한 믹스 목록 저장",
        (_, true) => "作成したミックスリストを保存",
        (Some("en"), false) => "Save the Studio image",
        (Some("zh-CN"), false) => "保存 Studio 图片",
        (Some("zh-TW"), false) => "儲存 Studio 圖片",
        (Some("ko"), false) => "Studio 이미지 저장",
        (_, false) => "Studio の画像を保存",
    }
}

#[tauri::command]
pub async fn save_studio_image(
    data_url: String,
    locale: Option<String>,
    state: State<'_, Atlas>,
) -> Result<Option<Value>, String> {
    let root = state.root.clone();
    let bytes = blocking(move || png(&data_url)).await?;
    let chosen = rfd::AsyncFileDialog::new()
        .set_title(title(locale.as_deref(), false))
        .set_file_name("Listening-Atlas-Studio.png")
        .add_filter("PNG", &["png"])
        .save_file()
        .await;
    let Some(file) = chosen else { return Ok(None) };
    let path = file.path().to_path_buf();
    blocking(move || {
        write_new(&path, &root, "png", &bytes)?;
        Ok(Some(json!({"saved":true})))
    })
    .await
}

#[tauri::command]
pub async fn save_mix(
    id: String,
    opts: Value,
    format: String,
    expected_uris: Vec<String>,
    locale: Option<String>,
    state: State<'_, Atlas>,
) -> Result<Option<Value>, String> {
    if !opts.is_object()
        || opts.to_string().len() > 16384
        || !matches!(format.as_str(), "csv" | "uris")
        || expected_uris.is_empty()
        || expected_uris.len() > 100
        || !expected_uris.iter().all(|s| track_uri(s))
    {
        return Err(INVALID.into());
    }
    let root = state.root.clone();
    let data_root = root.clone();
    let extension = if format == "csv" { "csv" } else { "txt" };
    let bytes = blocking(move || {
        let c = storage::connect(&storage::path(&data_root, &id)?, false)?;
        let tx = c.unchecked_transaction().map_err(|_| INVALID)?;
        let data = analysis::query(&tx, "mix", &opts)?;
        make_mix(&data, &expected_uris, &format)
    })
    .await?;
    let chosen = rfd::AsyncFileDialog::new()
        .set_title(title(locale.as_deref(), true))
        .set_file_name(format!("Listening-Atlas-Mix.{extension}"))
        .add_filter(if extension == "csv" { "CSV" } else { "TXT" }, &[extension])
        .save_file()
        .await;
    let Some(file) = chosen else { return Ok(None) };
    let path = file.path().to_path_buf();
    blocking(move || {
        write_new(&path, &root, extension, &bytes)?;
        Ok(Some(json!({"saved":true})))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
    fn raw_png(w: u32, h: u32) -> Vec<u8> {
        let bytes = vec![123; w as usize * h as usize * 4];
        let mut b = Vec::new();
        PngEncoder::new(&mut b)
            .write_image(&bytes, w, h, ExtendedColorType::Rgba8)
            .unwrap();
        b
    }
    #[test]
    fn studio_export_validates_pixels_and_format() {
        for (w, h) in [(1080, 1080), (1080, 1920), (1600, 900)] {
            let b = raw_png(w, h);
            let data = format!("data:image/png;base64,{}", STANDARD.encode(&b));
            let clean = png(&data).unwrap();
            assert_eq!(
                image::load_from_memory(&clean)
                    .unwrap()
                    .to_rgba8()
                    .dimensions(),
                (w, h)
            );
            let mut trailing = b;
            trailing.push(0);
            assert!(png(&format!(
                "data:image/png;base64,{}",
                STANDARD.encode(trailing)
            ))
            .is_err());
        }
        let bad = raw_png(1, 1);
        assert!(png(&format!("data:image/png;base64,{}", STANDARD.encode(bad))).is_err());
        assert!(png("data:image/svg+xml;base64,AAAA").is_err());
    }
    #[test]
    fn mix_order_and_spreadsheet_formulas() {
        let a = "spotify:track:AAAAAAAAAAAAAAAAAAAAAA".to_owned();
        let b = "spotify:track:BBBBBBBBBBBBBBBBBBBBBB".to_owned();
        let rows = json!({"rows":[{"uri":a,"title":" =TEST()","artist":"A, B","album":"A\"B","bucket":"new"},{"uri":b,"title":"架空曲","bucket":"familiar"}]});
        let uris = vec![a.clone(), b.clone()];
        let csv = String::from_utf8(make_mix(&rows, &uris, "csv").unwrap()).unwrap();
        assert!(
            csv.contains("\"' =TEST()\"") && csv.contains("\"A, B\"") && csv.contains("\"A\"\"B\"")
        );
        assert_eq!(
            String::from_utf8(make_mix(&rows, &uris, "uris").unwrap()).unwrap(),
            format!("{a}\n{b}\n")
        );
        assert!(make_mix(&rows, &[b, a], "csv").is_err());
        assert!(make_mix(&rows, &[uris[0].clone(), uris[0].clone()], "csv").is_err());
    }
    #[test]
    fn no_overwrite_or_profile_export() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("profile-root");
        fs::create_dir(&root).unwrap();
        let file = d.path().join("new.csv");
        assert!(write_new(&file, &root, "csv", b"first").is_ok());
        assert!(write_new(&file, &root, "csv", b"second").is_err());
        assert_eq!(fs::read(file).unwrap(), b"first");
        assert!(write_new(&root.join("a.csv"), &root, "csv", b"x").is_err());
        assert!(write_new(&d.path().join("a.sqlite3"), &root, "csv", b"x").is_err());
        assert!(!root.join("a.csv").exists());
    }
}
