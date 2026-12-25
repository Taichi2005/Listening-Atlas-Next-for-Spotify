//! Bounded raster decoding. Original paths and metadata never enter SQLite.
use super::{Result, MAX_INPUT_BYTES, MAX_PNG};
use image::{
    codecs::png::PngEncoder, DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader,
    Limits,
};
use std::{
    fs::File,
    io::{Cursor, Read},
    path::Path,
};

pub(super) const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const MAX_INPUT: u64 = MAX_INPUT_BYTES as u64;
const MAX_SIDE: u32 = 6000;
const MAX_PIXELS: u64 = 12_000_000;
const MAX_ALLOC: u64 = 128 * 1024 * 1024;
const EDGE: u32 = 360;

fn invalid() -> String {
    "PNG・JPEG・WebPの静止画像を確認できませんでした。破損・アニメーション・非対応形式は追加できません。".into()
}
fn oversized() -> String {
    "画像は8MiB以下、長辺6000pxかつ1200万画素以下にしてください。".into()
}
fn check_dims(w: u32, h: u32) -> Result<()> {
    if w == 0 || h == 0 {
        return Err(invalid());
    }
    if w > MAX_SIDE || h > MAX_SIDE || u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(oversized());
    }
    Ok(())
}
fn be(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes.try_into().unwrap())
}
fn le(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes.try_into().unwrap())
}
fn le24(bytes: &[u8]) -> u32 {
    u32::from(bytes[0]) | u32::from(bytes[1]) << 8 | u32::from(bytes[2]) << 16
}

/// PNG ancillary metadata can itself be compressed. Check chunk framing and
/// CRC, and pass only image-critical chunks (+ palette alpha) to the decoder.
/// APNG is rejected even when its first/default image would be decodable.
fn png_clean(bytes: &[u8], stored: bool) -> Result<Vec<u8>> {
    if !bytes.starts_with(PNG_SIGNATURE) {
        return Err(invalid());
    }
    let mut out = PNG_SIGNATURE.to_vec();
    let mut pos = 8usize;
    let mut found_image = false;
    let mut idat_closed = false;
    let mut palette = false;
    let mut transparency = false;
    let mut seen_header = false;
    let mut count = 0usize;
    while pos < bytes.len() {
        count += 1;
        if count > 4096 {
            return Err(invalid());
        }
        let head = bytes.get(pos..pos + 8).ok_or_else(invalid)?;
        let n = be(&head[..4]) as usize;
        let kind = &head[4..8];
        if !kind.iter().all(u8::is_ascii_alphabetic) || kind[2].is_ascii_lowercase() {
            return Err(invalid());
        }
        let end = pos
            .checked_add(12)
            .and_then(|i| i.checked_add(n))
            .ok_or_else(invalid)?;
        let payload = bytes.get(pos + 8..end - 4).ok_or_else(invalid)?;
        let check = bytes.get(end - 4..end).ok_or_else(invalid)?;
        if crc32(&bytes[pos + 4..end - 4]) != be(check) {
            return Err(invalid());
        }
        if !seen_header && kind != b"IHDR" {
            return Err(invalid());
        }
        if matches!(kind, b"acTL" | b"fcTL" | b"fdAT") {
            return Err(invalid());
        }
        if found_image && kind != b"IDAT" {
            idat_closed = true;
        }
        match kind {
            b"IHDR" => {
                if seen_header || n != 13 {
                    return Err(invalid());
                }
                let w = be(&payload[..4]);
                let h = be(&payload[4..8]);
                check_dims(w, h)?;
                if stored && (w > EDGE || h > EDGE || payload[8..13] != [8, 6, 0, 0, 0]) {
                    return Err(invalid());
                }
                seen_header = true;
            }
            b"IDAT" => {
                if idat_closed {
                    return Err(invalid());
                }
                found_image = true;
            }
            b"IEND" => {
                if n != 0 || !found_image || end != bytes.len() {
                    return Err(invalid());
                }
                out.extend_from_slice(&bytes[pos..end]);
                return Ok(out);
            }
            b"PLTE" => {
                if stored || palette || found_image || transparency {
                    return Err(invalid());
                }
                palette = true;
            }
            b"tRNS" => {
                if stored || transparency || found_image {
                    return Err(invalid());
                }
                transparency = true;
            }
            _ if stored || kind[0].is_ascii_uppercase() => return Err(invalid()),
            _ => {
                pos = end;
                continue;
            }
        }
        out.extend_from_slice(&bytes[pos..end]);
        pos = end;
    }
    Err(invalid())
}
fn crc32(bytes: &[u8]) -> u32 {
    const fn table() -> [u32; 256] {
        let mut t = [0; 256];
        let mut i = 0;
        while i < 256 {
            let mut c = i as u32;
            let mut j = 0;
            while j < 8 {
                c = if c & 1 != 0 {
                    (c >> 1) ^ 0xedb88320
                } else {
                    c >> 1
                };
                j += 1;
            }
            t[i] = c;
            i += 1;
        }
        t
    }
    const T: [u32; 256] = table();
    let mut c = !0u32;
    for b in bytes {
        c = T[((c ^ u32::from(*b)) & 255) as usize] ^ (c >> 8);
    }
    !c
}

/// JPEG SOF dimensions are enforced before construction of the actual decoder.
/// Permit a bounded number of progressive scans; reject trailing payload,
/// multi-image MPO, and unsupported frame encodings.
fn jpeg_check(bytes: &[u8]) -> Result<()> {
    let mut pos = 2usize;
    let mut dims = false;
    let mut scans = 0usize;
    let mut markers = 0usize;
    let mut entropy = false;
    loop {
        if entropy {
            while pos < bytes.len() && bytes[pos] != 0xff {
                pos += 1;
            }
        }
        if bytes.get(pos) != Some(&0xff) {
            return Err(invalid());
        }
        while bytes.get(pos) == Some(&0xff) {
            pos += 1;
        }
        let tag = *bytes.get(pos).ok_or_else(invalid)?;
        pos += 1;
        if entropy && (tag == 0 || (0xd0..=0xd7).contains(&tag)) {
            continue;
        }
        entropy = false;
        markers += 1;
        if markers > 4096 {
            return Err(invalid());
        }
        if tag == 0xd9 {
            return if dims && scans > 0 && pos == bytes.len() {
                Ok(())
            } else {
                Err(invalid())
            };
        }
        if tag == 0xd8 || tag == 0x00 || tag == 0x01 || (0xd0..=0xd7).contains(&tag) {
            return Err(invalid());
        }
        let h = bytes.get(pos..pos + 2).ok_or_else(invalid)?;
        let n = u16::from_be_bytes(h.try_into().unwrap()) as usize;
        if n < 2 {
            return Err(invalid());
        }
        let end = pos.checked_add(n).ok_or_else(invalid)?;
        let p = bytes.get(pos + 2..end).ok_or_else(invalid)?;
        if matches!(tag, 0xc0 | 0xc1 | 0xc2) {
            if dims || p.len() < 6 {
                return Err(invalid());
            }
            let h = u16::from_be_bytes([p[1], p[2]]) as u32;
            let w = u16::from_be_bytes([p[3], p[4]]) as u32;
            check_dims(w, h)?;
            dims = true;
        } else if matches!(tag,0xc3|0xc5..=0xc7|0xc9..=0xcb|0xcd..=0xcf|0xdc) {
            return Err(invalid());
        } else if tag == 0xda {
            scans += 1;
            if !dims || scans > 64 {
                return Err(invalid());
            }
            entropy = true;
        } else if tag == 0xe2 && p.starts_with(b"MPF\0") {
            return Err(invalid());
        }
        pos = end;
    }
}

/// Reject WebP animation and validate both canvas and coded frame dimensions
/// before decoding. No unsupported riff type or concatenated payload accepted.
fn webp_check(bytes: &[u8]) -> Result<()> {
    if bytes.len() < 12 || le(&bytes[4..8]) as usize + 8 != bytes.len() || &bytes[8..12] != b"WEBP"
    {
        return Err(invalid());
    }
    let mut pos = 12usize;
    let mut count = 0;
    let mut canvas = None;
    let mut frame = None;
    while pos < bytes.len() {
        count += 1;
        if count > 1024 {
            return Err(invalid());
        }
        let h = bytes.get(pos..pos + 8).ok_or_else(invalid)?;
        let kind = &h[..4];
        let n = le(&h[4..8]) as usize;
        let end = pos
            .checked_add(8)
            .and_then(|i| i.checked_add(n))
            .ok_or_else(invalid)?;
        let p = bytes.get(pos + 8..end).ok_or_else(invalid)?;
        match kind {
            b"VP8X" => {
                if count != 1 || n != 10 || p[0] & 2 != 0 {
                    return Err(invalid());
                }
                let d = (le24(&p[4..7]) + 1, le24(&p[7..10]) + 1);
                check_dims(d.0, d.1)?;
                canvas = Some(d);
            }
            b"ANIM" | b"ANMF" => return Err(invalid()),
            b"VP8 " => {
                if frame.is_some() || n < 10 || p[0] & 1 != 0 || &p[3..6] != b"\x9d\x01\x2a" {
                    return Err(invalid());
                }
                let w = u16::from_le_bytes([p[6], p[7]]) as u32 & 0x3fff;
                let h = u16::from_le_bytes([p[8], p[9]]) as u32 & 0x3fff;
                check_dims(w, h)?;
                frame = Some((w, h));
            }
            b"VP8L" => {
                if frame.is_some() || n < 5 || p[0] != 0x2f {
                    return Err(invalid());
                }
                let bits = le(&p[1..5]);
                if bits >> 29 != 0 {
                    return Err(invalid());
                }
                let w = (bits & 0x3fff) + 1;
                let h = ((bits >> 14) & 0x3fff) + 1;
                check_dims(w, h)?;
                frame = Some((w, h));
            }
            _ => {}
        }
        pos = end + (n & 1);
        if pos > bytes.len() || (n & 1 != 0 && bytes[end] != 0) {
            return Err(invalid());
        }
    }
    if frame.is_none() || (canvas.is_some() && canvas != frame) {
        return Err(invalid());
    }
    Ok(())
}
pub(super) fn thumbnail(mut b: Vec<u8>) -> Result<Vec<u8>> {
    if b.is_empty() {
        return Err(invalid());
    }
    if b.len() > MAX_INPUT_BYTES {
        return Err(oversized());
    }
    let format = if b.starts_with(PNG_SIGNATURE) {
        b = png_clean(&b, false)?;
        ImageFormat::Png
    } else if b.starts_with(b"\xff\xd8\xff") {
        jpeg_check(&b)?;
        ImageFormat::Jpeg
    } else if b.starts_with(b"RIFF") {
        webp_check(&b)?;
        ImageFormat::WebP
    } else {
        return Err(invalid());
    };
    let mut reader = ImageReader::with_format(Cursor::new(b), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_ALLOC);
    reader.limits(limits.clone());
    let mut decoder = reader.into_decoder().map_err(|_| invalid())?;
    let (w, h) = decoder.dimensions();
    check_dims(w, h)?;
    limits
        .reserve(decoder.total_bytes())
        .map_err(|_| oversized())?;
    decoder.set_limits(limits).map_err(|_| oversized())?;
    let orientation = decoder.orientation().map_err(|_| invalid())?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(|_| invalid())?;
    image.apply_orientation(orientation);
    if image.width() > EDGE || image.height() > EDGE {
        image = image.thumbnail(EDGE, EDGE);
    }
    // Re-encode pixels only: no source container bytes, metadata, EXIF,
    // comments, filenames, color profiles or other untrusted chunks.
    let mut png = encode(&image)?;
    if png.len() > MAX_PNG {
        png = encode(&image.thumbnail(256, 256))?;
    }
    if png.len() > MAX_PNG {
        return Err(oversized());
    }
    Ok(png)
}
/// Studio canvases use three fixed static dimensions. Strip all PNG metadata
/// and encode the full pixel matrix rather than generating an artwork thumbnail.
pub(super) fn studio_png(bytes: &[u8]) -> Result<Vec<u8>> {
    if bytes.len() > MAX_INPUT_BYTES || bytes.len() < 33 {
        return Err(oversized());
    }
    let clean = png_clean(bytes, false)?;
    let w = be(&clean[16..20]);
    let h = be(&clean[20..24]);
    if !matches!((w, h), (1080,1080) | (1080,1920) | (1600,900))
        || !matches!(clean[24..29], [8,2,0,0,0] | [8,6,0,0,0])
    {
        return Err(invalid());
    }
    let mut reader = ImageReader::with_format(Cursor::new(clean), ImageFormat::Png);
    let mut limits = Limits::default();
    limits.max_image_width = Some(1920);
    limits.max_image_height = Some(1920);
    limits.max_alloc = Some(32 * 1024 * 1024);
    reader.limits(limits);
    let rgba = reader.decode().map_err(|_| invalid())?.to_rgba8();
    if rgba.dimensions() != (w,h) { return Err(invalid()); }
    let mut out = Vec::new();
    PngEncoder::new(&mut out)
        .write_image(rgba.as_raw(),w,h,image::ExtendedColorType::Rgba8)
        .map_err(|_| invalid())?;
    if out.len() > 12 * 1024 * 1024 { return Err(oversized()); }
    png_clean(&out, false)
}
fn encode(image: &DynamicImage) -> Result<Vec<u8>> {
    let rgba = image.to_rgba8();
    let mut out = Vec::new();
    PngEncoder::new(&mut out)
        .write_image(
            rgba.as_raw(),
            rgba.width(),
            rgba.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|_| "画像を保存形式に変換できませんでした。".to_string())?;
    // Canonicalize even encoder-provided ancillary metadata, if present.
    let out = png_clean(&out, false)?;
    validate_stored_png(&out)?;
    Ok(out)
}
/// Validate every chunk CRC, canonical RGBA framing and dimensions before any
/// persisted bytes enter the WebView, without re-decoding the pixel matrix.
pub(super) fn validate_stored_png(bytes: &[u8]) -> Result<()> {
    if bytes.len() > MAX_PNG || !bytes.starts_with(PNG_SIGNATURE) {
        return Err(invalid());
    }
    let clean = png_clean(bytes, true)?;
    if clean != bytes {
        return Err(invalid());
    }
    Ok(())
}
pub(super) fn load_thumbnail(path: &Path) -> Result<Vec<u8>> {
    let file_error = || "選択されたローカル画像を開けませんでした。".to_string();
    if !path.is_absolute() {
        return Err(file_error());
    }
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        if !matches!(path.components().next(),Some(Component::Prefix(p)) if matches!(p.kind(),Prefix::Disk(_)|Prefix::VerbatimDisk(_)))
        {
            return Err(file_error());
        }
    }
    let meta = std::fs::symlink_metadata(path).map_err(|_| file_error())?;
    if !meta.is_file() {
        return Err(file_error());
    }
    if meta.len() == 0 {
        return Err(invalid());
    }
    if meta.len() > MAX_INPUT {
        return Err(oversized());
    }
    let file = File::open(path).map_err(|_| file_error())?;
    let mut bytes = Vec::new();
    file.take(MAX_INPUT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| file_error())?;
    if bytes.len() as u64 > MAX_INPUT {
        return Err(oversized());
    }
    thumbnail(bytes)
}

#[cfg(test)]
pub(super) fn fixture_chunk(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut v = (payload.len() as u32).to_be_bytes().to_vec();
    v.extend_from_slice(kind);
    v.extend_from_slice(payload);
    v.extend_from_slice(&crc32(&v[4..]).to_be_bytes());
    v
}
