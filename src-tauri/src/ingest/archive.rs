use super::{check, R};
use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
    sync::atomic::AtomicBool,
};
use zip::ZipArchive;
use sha2::{Digest, Sha256};
pub(super) const MAX_TOTAL: u64 = 1024 * 1024 * 1024;
const MAX_FILE: u64 = 64 * 1024 * 1024;
const MAX_ZIP: u64 = 384 * 1024 * 1024;
const MAX_ENTRIES: usize = 2048;
pub(super) fn invalid() -> String {
    "ZIPの構造・内容を確認できません。元のSpotify ZIPを選んでください。".into()
}
fn io<T>(r: std::io::Result<T>) -> R<T> {
    r.map_err(|_| invalid())
}
fn u16le(v: &[u8], i: usize) -> usize {
    u16::from_le_bytes([v[i], v[i + 1]]) as usize
}
fn u32le(v: &[u8], i: usize) -> u64 {
    u32::from_le_bytes(v[i..i + 4].try_into().unwrap()) as u64
}
pub(super) struct Member {
    pub name: String,
    pub dir: bool,
    size: u64,
    packed: u64,
    offset: u64,
    flags: usize,
    method: usize,
    crc: u64,
}
pub(super) struct Archive {
    pub kind: &'static str,
    pub zip: ZipArchive<File>,
    pub entries: Vec<Member>,
    pub size: u64,
}
fn path_ok(n: &str) -> bool {
    if n.len() > 512
        || !n.is_ascii()
        || n.starts_with('/')
        || n.contains(['\\', ':', '<', '>', '"', '|', '?', '*'])
    {
        return false;
    }
    n.strip_suffix('/').unwrap_or(n).split('/').all(|s| {
        if s.is_empty()
            || s.len() > 192
            || s == "."
            || s == ".."
            || s.ends_with([' ', '.'])
            || s.bytes().any(|b| b < 32 || b == 127)
        {
            return false;
        }
        let base = s.split('.').next().unwrap().to_ascii_uppercase();
        !matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CLOCK$")
            && !(base.len() == 4
                && (base.starts_with("COM") || base.starts_with("LPT"))
                && base.as_bytes()[3].is_ascii_digit())
    })
}
fn range(s: u64, p: u64) -> R<()> {
    if s > MAX_FILE || (s > 1024 * 1024 && s > p.saturating_mul(800)) {
        return Err("ZIPの展開サイズまたは圧縮率が安全上限を超えています。".into());
    }
    Ok(())
}
/// Read standard single-disk central-directory records before asking the ZIP
/// library to build its name index. Duplicate source records must not disappear
/// into an indexed map. The bounded format deliberately excludes large ZIP64.
fn inventory(f: &mut File, len: u64, cancel: &AtomicBool) -> R<Vec<Member>> {
    if !(22..=MAX_ZIP).contains(&len) {
        return Err(invalid());
    }
    let tail_len = len.min(65557) as usize;
    io(f.seek(SeekFrom::End(-(tail_len as i64))))?;
    let mut tail = vec![0; tail_len];
    io(f.read_exact(&mut tail))?;
    let ei = (0..=tail_len - 22)
        .rev()
        .find(|&i| &tail[i..i + 4] == b"PK\x05\x06" && i + 22 + u16le(&tail, i + 20) == tail_len)
        .ok_or_else(invalid)?;
    let e = &tail[ei..];
    let count = u16le(e, 10);
    if u16le(e, 4) != 0
        || u16le(e, 6) != 0
        || u16le(e, 8) != count
        || count == 0
        || count > MAX_ENTRIES
    {
        return Err(invalid());
    }
    let size = u32le(e, 12);
    let begin = u32le(e, 16);
    if size > 8 * 1024 * 1024 || begin + size != len - (tail_len - ei) as u64 {
        return Err(invalid());
    }
    io(f.seek(SeekFrom::Start(begin)))?;
    let mut cd = vec![0; size as usize];
    io(f.read_exact(&mut cd))?;
    let mut i = 0usize;
    let mut names = HashSet::new();
    let mut members = Vec::with_capacity(count);
    let mut sum = 0u64;
    let mut files = HashSet::new();
    let mut dirs = HashSet::new();
    for _ in 0..count {
        check(cancel)?;
        let h = cd.get(i..i + 46).ok_or_else(invalid)?;
        if &h[..4] != b"PK\x01\x02" {
            return Err(invalid());
        }
        let n = u16le(h, 28);
        let ext = u16le(h, 30);
        let comm = u16le(h, 32);
        let name = std::str::from_utf8(cd.get(i + 46..i + 46 + n).ok_or_else(invalid)?)
            .map_err(|_| invalid())?;
        if !path_ok(name) || !names.insert(name.trim_end_matches('/').to_ascii_lowercase()) {
            return Err(invalid());
        }
        let flags = u16le(h, 8);
        let method = u16le(h, 10);
        let packed = u32le(h, 20);
        let size = u32le(h, 24);
        let offset = u32le(h, 42);
        if flags & !0x080e != 0
            || (method != 0 && method != 8)
            || u16le(h, 34) != 0
            || offset >= begin
        {
            return Err(invalid());
        }
        let dir = name.ends_with('/');
        let attr = u32le(h, 38);
        let typ = (attr >> 16) & 0xf000;
        if (typ != 0 && typ != if dir { 0x4000 } else { 0x8000 })
            || attr & 0x400 != 0
            || (attr & 16 != 0 && !dir)
            || (dir && size != 0 && size != 11)
        {
            return Err(invalid());
        }
        if dir {
            dirs.insert(name.trim_end_matches('/').to_ascii_lowercase());
        } else {
            files.insert(name.to_ascii_lowercase());
        }
        let mut prefix = name;
        while let Some((parent, _)) = prefix.rsplit_once('/') {
            dirs.insert(parent.to_ascii_lowercase());
            prefix = parent;
        }
        range(size, packed)?;
        sum += size;
        if sum > MAX_TOTAL {
            return Err(invalid());
        }
        members.push(Member {
            name: name.to_owned(),
            dir,
            size,
            packed,
            offset,
            flags,
            method,
            crc: u32le(h, 16),
        });
        i += 46 + n + ext + comm;
        if i > cd.len() {
            return Err(invalid());
        }
    }
    if i != cd.len() || files.iter().any(|f| dirs.contains(f)) {
        return Err(invalid());
    }
    let mut spans = Vec::new();
    for m in &members {
        check(cancel)?;
        io(f.seek(SeekFrom::Start(m.offset)))?;
        let mut h = [0u8; 30];
        io(f.read_exact(&mut h))?;
        if &h[..4] != b"PK\x03\x04"
            || u16le(&h, 6) != m.flags
            || u16le(&h, 8) != m.method
            || u16le(&h, 26) != m.name.len()
        {
            return Err(invalid());
        }
        let mut n = vec![0; m.name.len()];
        io(f.read_exact(&mut n))?;
        if n != m.name.as_bytes() {
            return Err(invalid());
        }
        let end = m.offset + 30 + m.name.len() as u64 + u16le(&h, 28) as u64 + m.packed;
        if end > begin {
            return Err(invalid());
        }
        if m.flags & 8 == 0 {
            if u32le(&h, 14) != m.crc || u32le(&h, 18) != m.packed || u32le(&h, 22) != m.size {
                return Err(invalid());
            }
            spans.push((m.offset, end));
        } else {
            io(f.seek(SeekFrom::Start(end)))?;
            let mut d = [0u8; 16];
            io(f.read_exact(&mut d))?;
            let off = if &d[..4] == b"PK\x07\x08" { 4 } else { 0 };
            if u32le(&d, off) != m.crc
                || u32le(&d, off + 4) != m.packed
                || u32le(&d, off + 8) != m.size
                || end + (off + 12) as u64 > begin
            {
                return Err(invalid());
            }
            spans.push((m.offset, end + (off + 12) as u64))
        }
    }
    spans.sort_unstable();
    if spans.windows(2).any(|w| w[0].1 > w[1].0) {
        return Err(invalid());
    }
    Ok(members)
}
pub(super) fn open(path: &Path, cancel: &AtomicBool) -> R<Archive> {
    let f = File::open(path).map_err(|_| "選んだZIPを開けませんでした。".to_string())?;
    open_file(f, cancel)
}
fn fingerprint(f: &mut File, cancel: &AtomicBool) -> R<String> {
    let meta = io(f.metadata())?;
    if !meta.is_file() || !(22..=MAX_ZIP).contains(&meta.len()) {
        return Err(invalid());
    }
    io(f.seek(SeekFrom::Start(0)))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    let mut bytes = 0u64;
    loop {
        check(cancel)?;
        let n = io(f.read(&mut buf))?;
        if n == 0 { break; }
        bytes += n as u64;
        if bytes > meta.len() || bytes > MAX_ZIP { return Err(invalid()); }
        hasher.update(&buf[..n]);
    }
    if bytes != meta.len() || io(f.metadata())?.len() != bytes { return Err(invalid()); }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
pub(super) fn open_hashed(path: &Path, cancel: &AtomicBool) -> R<(Archive,String)> {
    // On Windows hold a read-sharing-only handle for the complete hash/
    // extraction/hash cycle, denying concurrent write/delete opens. Other
    // platforms still use the same handle, CRCs and before/after digests.
    let mut opts = std::fs::OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.share_mode(1); // FILE_SHARE_READ
    }
    let mut f = opts.open(path).map_err(|_| "選んだZIPを開けませんでした。".to_string())?;
    let hash = fingerprint(&mut f, cancel)?;
    let a = open_file(f, cancel)?;
    Ok((a, hash))
}
pub(super) fn verify_hash(mut file: File, expected: &str, cancel: &AtomicBool) -> R<()> {
    if fingerprint(&mut file, cancel)? != expected {
        return Err("data.import.historyArchiveChanged".into());
    }
    Ok(())
}
fn open_file(mut f: File, cancel: &AtomicBool) -> R<Archive> {
    let meta = io(f.metadata())?;
    if !meta.is_file() {
        return Err(invalid());
    }
    let entries = inventory(&mut f, meta.len(), cancel)?;
    let mut zip = ZipArchive::new(f).map_err(|_| invalid())?;
    if zip.len() != entries.len() {
        return Err(invalid());
    }
    let mut kinds = HashSet::new();
    let mut singles = HashSet::new();
    let mut size = 0;
    for (i, m) in entries.iter().enumerate() {
        check(cancel)?;
        let z = zip.by_index(i).map_err(|_| invalid())?;
        if z.name_raw() != m.name.as_bytes()
            || z.size() != m.size
            || z.compressed_size() != m.packed
        {
            return Err(invalid());
        }
        size += m.size;
        if m.dir {
            continue;
        }
        let name = m.name.rsplit('/').next().unwrap();
        if let Some(k) = super::normalize::classify(name) {
            if !singles.insert(name.to_ascii_lowercase()) {
                return Err(invalid());
            }
            kinds.insert(k);
        }
    }
    if kinds.len() != 1 {
        return Err("ZIPの種類が不明、または複数の種類が混在しています。Spotifyの元のZIPを1種類ずつ指定してください。".into());
    }
    Ok(Archive {
        kind: *kinds.iter().next().unwrap(),
        zip,
        entries,
        size,
    })
}
pub(super) fn read(
    r: &mut impl Read,
    m: &Member,
    done: &mut u64,
    total: u64,
    progress: &mut dyn FnMut(u64, u64, &str),
    cancel: &AtomicBool,
) -> R<Vec<u8>> {
    let keep = m.dir || m.name.ends_with(".json");
    let mut data = Vec::new();
    let mut bytes = 0u64;
    let mut buf = [0u8; 32768];
    loop {
        check(cancel)?;
        let n = io(r.read(&mut buf))?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        *done += n as u64;
        if bytes > m.size || *done > total {
            return Err(invalid());
        }
        range(bytes, m.packed)?;
        if keep {
            data.extend_from_slice(&buf[..n]);
        }
        if bytes % (2 * 1024 * 1024) < n as u64 {
            progress(*done, total, "ZIPを読み込み中");
        }
    }
    if bytes != m.size {
        return Err(invalid());
    }
    if m.dir && bytes > 0 {
        let base = m
            .name
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("");
        if ![
            "Spotify Extended Streaming History",
            "Spotify Account Data",
            "Spotify Technical Log Information",
        ]
        .contains(&base)
            || !data.eq_ignore_ascii_case(b"placeholder")
        {
            return Err(invalid());
        }
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive_names_and_size_limits() {
        for n in [
            "../a.json",
            "a/../b",
            "/root.json",
            "C:/file.json",
            r"a\x.json",
            "a.json:tag",
            "con.txt",
            "a//b",
            "x/aux.json",
            "x./y",
            "x /y",
            "",
        ] {
            assert!(!path_ok(n), "accepted {n:?}")
        }
        assert!(path_ok("Spotify Technical Log Information/Download_1.json"));
        assert!(range(0, 0).is_ok());
        assert!(range(MAX_FILE + 1, 100_000).is_err());
        assert!(range(4_000_000, 100).is_err())
    }
    #[test]
    fn directory_marker_and_actual_bounds() {
        let f = AtomicBool::new(false);
        let m = Member {
            name: "Spotify Extended Streaming History/".into(),
            dir: true,
            size: 11,
            packed: 13,
            offset: 0,
            flags: 0,
            method: 8,
            crc: 0,
        };
        for (s, ok) in [
            (b"placeholder".as_slice(), true),
            (b"othermarker".as_slice(), false),
            (b"placeholder?".as_slice(), false),
        ] {
            let mut r = s;
            assert_eq!(
                read(&mut r, &m, &mut 0, 11, &mut |_, _, _| {}, &f).is_ok(),
                ok
            )
        }
    }
}
