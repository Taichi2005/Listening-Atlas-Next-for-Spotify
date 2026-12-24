use super::*;
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use std::{
    fs,
    io::Cursor,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);
const A: &str = "spotify:track:AAAAAAAAAAAAAAAAAAAAAA";
const B: &str = "spotify:track:BBBBBBBBBBBBBBBBBBBBBB";
const ALBUM: &str = "spotify:album:CCCCCCCCCCCCCCCCCCCCCC";
const OTHER: &str = "spotify:album:DDDDDDDDDDDDDDDDDDDDDD";
fn song(uri: &str) -> ArtworkKey {
    ArtworkKey {
        track: Some(uri.into()),
        album: None,
        artist: None,
    }
}
fn album(artist: &str, album: &str) -> ArtworkKey {
    ArtworkKey {
        track: None,
        artist: Some(artist.into()),
        album: Some(album.into()),
    }
}
fn album_id(uri: &str) -> ArtworkKey {
    ArtworkKey {
        track: None,
        artist: None,
        album: Some(uri.into()),
    }
}
fn combined(uri: &str, artist: &str, rec: &str) -> ArtworkKey {
    ArtworkKey {
        track: Some(uri.into()),
        artist: Some(artist.into()),
        album: Some(rec.into()),
    }
}
fn conn() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    init(&c).unwrap();
    c
}
struct Temp(PathBuf);
impl Temp {
    fn new(data: &[u8]) -> Self {
        let p = std::env::temp_dir().join(format!(
            "atlas-artwork-synthetic-{}-{}.fixture",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&p)
            .unwrap();
        use std::io::Write;
        (&f).write_all(data).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
fn fixture(fmt: ImageFormat, w: u32, h: u32, tint: u8) -> Vec<u8> {
    let im = DynamicImage::ImageRgba8(RgbaImage::from_fn(w, h, |x, y| {
        Rgba([tint, x as u8, y as u8, 255])
    }));
    let mut buf = Cursor::new(Vec::new());
    if fmt == ImageFormat::Jpeg {
        DynamicImage::ImageRgb8(im.to_rgb8())
            .write_to(&mut buf, fmt)
            .unwrap();
    } else {
        im.write_to(&mut buf, fmt).unwrap();
    }
    buf.into_inner()
}
fn png(tint: u8) -> Temp {
    Temp::new(&fixture(ImageFormat::Png, 48, 32, tint))
}
fn data(r: &Value) -> Vec<u8> {
    STANDARD
        .decode(
            r.as_str()
                .unwrap()
                .strip_prefix("data:image/png;base64,")
                .unwrap(),
        )
        .unwrap()
}
fn get_one(c: &Connection, k: &ArtworkKey) -> Value {
    lookup(c, &[k.clone()]).unwrap()["items"][0].clone()
}

#[test]
fn precedence_and_replacement_and_profile_isolation() {
    let c = conn();
    let c2 = conn();
    init(&c).unwrap();
    let shared = album("Artist A", "Same Name");
    let a = combined(A, "Artist A", "Same Name");
    let b = combined(B, "Artist A", "Same Name");
    let first = put(&c, &shared, &png(10).0).unwrap();
    assert_eq!(get_one(&c, &a)["source"], "album");
    assert_eq!(get_one(&c, &b)["data"], first["data"]);
    assert_eq!(get_one(&c2, &a)["data"], Value::Null);
    let private = put(&c, &a, &png(40).0).unwrap();
    assert_eq!(private["source"], "track");
    assert_eq!(get_one(&c, &a)["data"], private["data"]);
    assert_eq!(get_one(&c, &b)["data"], first["data"]);
    let next = put(&c, &song(&A[14..]), &png(50).0).unwrap();
    assert_ne!(private["data"], next["data"]);
    assert_eq!(get_one(&c, &a)["data"], next["data"]);
    let original = get_one(&c, &a);
    assert!(put(&c, &a, &Temp::new(b"not image").0).is_err());
    assert_eq!(get_one(&c, &a), original);
    remove(&c, &a).unwrap();
    assert_eq!(get_one(&c, &a)["source"], "album");
    remove(&c, &shared).unwrap();
    assert_eq!(get_one(&c, &b)["source"], Value::Null);
}
#[test]
fn name_and_id_separation_and_known_ambiguous_edition() {
    let c = conn();
    c.execute_batch("CREATE TABLE saved(uri TEXT,kind TEXT,title TEXT,artist TEXT,album TEXT)")
        .unwrap();
    let key = album("Artist", "Same");
    let t = png(20);
    put(&c, &key, &t.0).unwrap();
    assert_eq!(get_one(&c, &album(" Artist ", " Same "))["source"], "album");
    for k in [
        album("Other", "Same"),
        album("artist", "Same"),
        album("Artist", "same"),
        album("Artist", "Same  name"),
        album_id(ALBUM),
    ] {
        assert_eq!(get_one(&c, &k)["source"], Value::Null)
    }
    c.execute(
        "INSERT INTO saved VALUES(?,'album','Same','Artist','Same')",
        [ALBUM],
    )
    .unwrap();
    assert_eq!(get_one(&c, &key)["source"], "album");
    c.execute(
        "INSERT INTO saved VALUES(?,'album','Same','Artist','Same')",
        [OTHER],
    )
    .unwrap();
    assert_eq!(get_one(&c, &key)["source"], Value::Null);
    assert!(put(&c, &key, &t.0).is_err());
    let one = put(&c, &album_id(ALBUM), &t.0).unwrap();
    assert_eq!(get_one(&c, &album_id(ALBUM))["data"], one["data"]);
    assert_eq!(get_one(&c, &album_id(OTHER))["data"], Value::Null);
    let own = combined(A, "Artist", "Same");
    put(&c, &own, &t.0).unwrap();
    assert_eq!(get_one(&c, &own)["source"], "track");
    remove(&c, &key).unwrap();
    assert_eq!(get_one(&c, &own)["source"], "track");
}
#[test]
fn bounded_lookup_and_bad_keys() {
    let c = conn();
    assert_eq!(lookup(&c, &[]).unwrap()["items"], json!([]));
    let k = song(A);
    assert!(lookup(&c, &vec![k.clone(); 17]).is_err());
    let malformed = [
        song("spotify:episode:AAAAAAAAAAAAAAAAAAAAAA"),
        song("https://example.invalid/value"),
        song("spotify:track:short"),
        album("", "A"),
        album_id("not a uri"),
        ArtworkKey {
            track: None,
            album: None,
            artist: None,
        },
    ];
    for x in malformed {
        assert!(lookup(&c, &[k.clone(), x]).is_err());
    }
    let r = lookup(&c, &[k.clone(), k.clone(), song(B)]).unwrap();
    assert_eq!(r["items"].as_array().unwrap().len(), 3);
    assert_eq!(r["items"][0], r["items"][1]);
    assert_eq!(r["items"][2]["key"]["track"], B);
}
#[test]
fn png_jpeg_webp_decode_convert_and_preserve_full_frame() {
    let c = conn();
    for fmt in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
        let source = fixture(fmt, 900, 300, 123);
        let t = Temp::new(&source);
        let r = put(&c, &song(A), &t.0).unwrap();
        let bytes = data(&r["data"]);
        assert!(bytes.starts_with(raster::PNG_SIGNATURE));
        let im = image::load_from_memory_with_format(&bytes, ImageFormat::Png).unwrap();
        assert_eq!((im.width(), im.height()), (360, 120));
        assert!(bytes.len() <= MAX_PNG);
        assert_eq!(fs::read(&t.0).unwrap(), source);
    }
}
#[test]
fn metadata_and_chunks_never_persist() {
    let mut p = fixture(ImageFormat::Png, 37, 23, 1);
    let marker = b"private-key\0synthetic-private-name";
    p.splice(33..33, raster::fixture_chunk(b"tEXt", marker));
    let c = conn();
    let t = Temp::new(&p);
    let r = put(&c, &song(A), &t.0).unwrap();
    let stored = data(&r["data"]);
    assert!(!stored.windows(marker.len()).any(|x| x == marker));
    assert_eq!(
        stored,
        c.query_row("SELECT png FROM artwork", [], |r| r.get::<_, Vec<u8>>(0))
            .unwrap()
    );
    assert_eq!(
        c.query_row("SELECT mime FROM artwork", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "image/png"
    );
    assert!(!r.to_string().contains(&t.0.to_string_lossy().to_string()));
}
#[test]
fn rejects_malformed_animation_bombs_and_trailing_payload() {
    let c = conn();
    let key = song(A);
    let good = png(1);
    let expected = put(&c, &key, &good.0).unwrap();
    let valid = fixture(ImageFormat::Png, 20, 20, 1);
    let mut animated = valid.clone();
    animated.splice(
        33..33,
        raster::fixture_chunk(b"acTL", &[0, 0, 0, 1, 0, 0, 0, 0]),
    );
    let mut corrupt = valid.clone();
    corrupt[29] ^= 1;
    let mut trailing = valid.clone();
    trailing.extend_from_slice(b"<svg/>");
    let mut big = valid.clone();
    let mut ihdr = valid[16..29].to_vec();
    ihdr[..4].copy_from_slice(&6001u32.to_be_bytes());
    big.splice(8..33, raster::fixture_chunk(b"IHDR", &ihdr));
    let mut huge_pixels = valid.clone();
    ihdr[..4].copy_from_slice(&5000u32.to_be_bytes());
    ihdr[4..8].copy_from_slice(&5000u32.to_be_bytes());
    huge_pixels.splice(8..33, raster::fixture_chunk(b"IHDR", &ihdr));
    let mut fakewebp = b"RIFF".to_vec();
    fakewebp.extend_from_slice(&22u32.to_le_bytes());
    fakewebp.extend_from_slice(b"WEBPVP8X");
    fakewebp.extend_from_slice(&10u32.to_le_bytes());
    fakewebp.extend_from_slice(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let mut jpeg_trailing = fixture(ImageFormat::Jpeg, 20, 20, 1);
    jpeg_trailing.extend_from_slice(b"x");
    for bytes in [
        vec![],
        b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(),
        b"<html/>".to_vec(),
        b"GIF89a".to_vec(),
        valid[..40].to_vec(),
        animated,
        corrupt,
        trailing,
        big,
        huge_pixels,
        fakewebp,
        jpeg_trailing,
        vec![0; 8 * 1024 * 1024 + 1],
    ] {
        let t = Temp::new(&bytes);
        assert!(put(&c, &key, &t.0).is_err());
        assert_eq!(get_one(&c, &key)["data"], expected["data"]);
    }
}
#[test]
fn quota_atomic_and_reopen() {
    let c = conn();
    let t = png(1);
    let small = fixture(ImageFormat::Png, 1, 1, 1);
    for i in 0..MAX_PROFILE_ITEMS {
        c.execute(
            "INSERT INTO artwork(scope,first_key,second_key,png) VALUES(2,?1,'album',?2)",
            params![format!("artist{i}"), &small],
        )
        .unwrap();
    }
    assert!(put(&c, &song(A), &t.0).is_err());
    assert!(put(&c, &album("artist0", "album"), &t.0).is_ok());
    remove(&c, &album("artist1", "album")).unwrap();
    assert!(put(&c, &song(A), &t.0).is_ok());
    let path = Temp::new(&[]);
    let expected = {
        let p = Connection::open(&path.0).unwrap();
        init(&p).unwrap();
        put(&p, &song(A), &t.0).unwrap()
    };
    let p = Connection::open(&path.0).unwrap();
    init(&p).unwrap();
    assert_eq!(get_one(&p, &song(A))["data"], expected["data"]);
}
#[test]
fn legacy_profile_migration_preserves_history_and_byte_quota() {
    let c = Connection::open_in_memory().unwrap();
    crate::ingest::init(&c).unwrap();
    c.execute("INSERT INTO sources(kind) VALUES('account')", [])
        .unwrap();
    c.execute("INSERT INTO plays(source,ts,ms,media,title) VALUES('account',1735689600,10,'music','Synthetic')",[]).unwrap();
    c.execute_batch(
        "CREATE TABLE marks(key TEXT PRIMARY KEY); INSERT INTO marks VALUES('synthetic')",
    )
    .unwrap();
    assert!(!c
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='artwork')",
            [],
            |r| r.get::<_, bool>(0)
        )
        .unwrap());
    init(&c).unwrap();
    init(&c).unwrap();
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
    // Synthetic quota-pressure rows bypass the input codec. They cannot
    // appear in the UI, and are used solely to cover the byte cap.
    for i in 0..128 {
        c.execute("INSERT INTO artwork(scope,first_key,second_key,png) VALUES(2,?1,'album',zeroblob(524288))",params![format!("quota{i}")]).unwrap();
    }
    let t = png(1);
    assert!(put(&c, &song(A), &t.0).is_err());
    remove(&c, &album("quota0", "album")).unwrap();
    assert!(put(&c, &song(A), &t.0).is_ok());
    assert_eq!(
        c.query_row("SELECT count(*) FROM artwork", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        128
    );
}
#[test]
fn corrupted_saved_blob_never_crosses_ipc() {
    let c = conn();
    let key = song(A);
    let t = png(9);
    let old = put(&c, &key, &t.0).unwrap();
    let mut broken = data(&old["data"]);
    broken[29] ^= 1;
    let oversized = fixture(ImageFormat::Png, 361, 1, 10);
    let mut extra = data(&old["data"]);
    extra.splice(33..33, raster::fixture_chunk(b"tEXt", b"key\0private"));
    let mut animation = data(&old["data"]);
    animation.splice(
        33..33,
        raster::fixture_chunk(b"acTL", &[0, 0, 0, 1, 0, 0, 0, 0]),
    );
    for invalid in [
        broken,
        oversized,
        extra,
        animation,
        raster::PNG_SIGNATURE.to_vec(),
    ] {
        c.execute("UPDATE artwork SET png=?1", [invalid]).unwrap();
        assert!(lookup(&c, &[key.clone()]).is_err());
    }
    put(&c, &key, &t.0).unwrap();
    assert_eq!(get_one(&c, &key)["data"], old["data"]);
}
#[test]
fn spotify_prefixed_title_and_legacy_saved_title_fallback() {
    let c = conn();
    c.execute_batch("CREATE TABLE saved(uri TEXT,kind TEXT,title TEXT,artist TEXT,album TEXT)")
        .unwrap();
    let label = "spotify:album:CCCCCCCCCCCCCCCCCCCCCC";
    let k = album("Artist", label);
    let t = png(3);
    assert!(put(&c, &k, &t.0).is_ok());
    assert_eq!(get_one(&c, &album_id(label))["source"], Value::Null);
    c.execute(
        "INSERT INTO saved VALUES(?,'album',?,'Artist','')",
        params![ALBUM, label],
    )
    .unwrap();
    c.execute(
        "INSERT INTO saved VALUES('spotify:album:invalid','album',?,'Artist','')",
        [label],
    )
    .unwrap();
    assert_eq!(get_one(&c, &k)["source"], "album");
    c.execute(
        "INSERT INTO saved VALUES(?,'album',?,'Artist','')",
        params![OTHER, label],
    )
    .unwrap();
    assert_eq!(get_one(&c, &k)["source"], Value::Null);
}

#[test]
fn network_byte_entry_matches_local_picker_and_limits() {
    for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
        let b = fixture(format, 900, 300, 42);
        let t = Temp::new(&b);
        let from_file = raster::load_thumbnail(&t.0).unwrap();
        assert_eq!(sanitize_thumbnail(b).unwrap(), from_file);
    }
    let mut invalid = fixture(ImageFormat::Png, 1, 1, 42);
    invalid.resize(MAX_INPUT_BYTES + 1, 0);
    for b in [vec![], b"<html/>".to_vec(), b"GIF89a".to_vec(), invalid] {
        assert!(sanitize_thumbnail(b).is_err());
    }
}
