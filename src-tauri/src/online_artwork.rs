//! Opt-in, metadata-only, album representative artwork lookup.
//! No Spotify API, credentials, audio, persistent art cache, or arbitrary URLs.
//! MusicBrainz search / Cover Art Archive: see docs/README for rights and limits.
use crate::artwork::{sanitize_thumbnail, ArtworkKey, MAX_INPUT_BYTES};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use reqwest::{blocking::Client, header, redirect::Policy, Url};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    io::Read,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, OnceLock, TryLockError,
    },
    thread,
    time::{Duration, Instant},
};
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

#[cfg(test)]
mod tests;

const MAX_KEYS: usize = 16;
// A search result must be exhausted before an exact match can be considered unique.
const SEARCH_LIMIT: usize = 100;
const MAX_JSON: usize = 2 * 1024 * 1024;
const MAX_NAME: usize = 1024;
const MAX_ENTRIES: usize = 96;
const MAX_CACHE_BYTES: usize = 32 * 1024 * 1024;
const FOUND_TTL: Duration = Duration::from_secs(30 * 60);
const MISS_TTL: Duration = Duration::from_secs(5 * 60);
const RATE_SPACING: Duration = Duration::from_millis(1050);
const UA: &str = concat!(
    "Listening-Atlas-Next/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/Taichi2005/Listening-Atlas-Next)"
);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    Found { mbid: String, data: String },
    Missing,
    Ambiguous,
    Error,
    Deferred,
    Disabled,
}
impl Outcome {
    fn status(&self) -> &'static str {
        match self {
            Self::Found { .. } => "found",
            Self::Missing => "missing",
            Self::Ambiguous => "ambiguous",
            Self::Error => "error",
            Self::Deferred => "deferred",
            Self::Disabled => "disabled",
        }
    }
    fn response(&self, key: &ArtworkKey) -> Value {
        match self {
            Self::Found { mbid, data } => json!({
                "key": key, "source": "online", "data": data, "mbid": mbid, "status": self.status()
            }),
            _ => json!({
                "key": key, "source": null, "data": null, "mbid": null, "status": self.status()
            }),
        }
    }
    fn ttl(&self) -> Duration {
        match self {
            Self::Found { .. } => FOUND_TTL,
            _ => MISS_TTL,
        }
    }
    fn bytes(&self) -> usize {
        match self {
            Self::Found { data, .. } => data.len(),
            _ => 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Pair {
    artist: String,
    album: String,
}
fn valid_name(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() || s.len() > MAX_NAME || s.chars().any(char::is_control) {
        return false;
    }
    // Export data may contain malformed fields. Never send obvious paths,
    // URL-like values, IP address literals or email-like tokens to a catalog.
    let lower = s.to_ascii_lowercase();
    let literal = s
        .strip_prefix('[')
        .and_then(|v| v.strip_suffix(']'))
        .unwrap_or(s);
    let email_like = s.split_whitespace().any(|token| {
        token
            .split_once('@')
            .is_some_and(|(local, domain)| !local.is_empty() && !domain.is_empty())
    });
    let ipv4_like = {
        let parts: Vec<_> = literal.split('.').collect();
        parts.len() == 4
            && parts.iter().all(|p| {
                !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u8>().is_ok()
            })
    };
    !lower.starts_with("spotify:")
        && !lower.starts_with("file:")
        && !email_like
        && !ipv4_like
        && literal.parse::<std::net::IpAddr>().is_err()
        && !s.contains("://")
        && !s.starts_with('/')
        && !s.starts_with("~/")
        && !s.starts_with('\\')
        && !(s.as_bytes().get(1) == Some(&b':')
            && s.as_bytes()
                .get(2)
                .is_some_and(|c| *c == b'\\' || *c == b'/'))
}
fn normalize(s: &str) -> String {
    // Preserve punctuation, accents, release/version labels and distinct names.
    // Match canonical Unicode composition, case, and whitespace only.
    let lower: String = s.nfc().flat_map(char::to_lowercase).collect();
    lower
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .nfc()
        .collect()
}
impl Pair {
    fn from_key(key: &ArtworkKey) -> Option<(Self, Self)> {
        let artist = key.artist.as_deref()?;
        let album = key.album.as_deref()?;
        if !valid_name(artist) || !valid_name(album) {
            return None;
        }
        let raw = Self {
            artist: artist.trim().to_owned(),
            album: album.trim().to_owned(),
        };
        let canonical = Self {
            artist: normalize(artist),
            album: normalize(album),
        };
        Some((raw, canonical))
    }
}
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        if matches!(
            ch,
            '+' | '-'
                | '&'
                | '|'
                | '!'
                | '('
                | ')'
                | '{'
                | '}'
                | '['
                | ']'
                | '^'
                | '"'
                | '~'
                | '*'
                | '?'
                | ':'
                | '\\'
                | '/'
        ) {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
    out
}
fn group_url(pair: &Pair) -> Url {
    let mut url = Url::parse("https://musicbrainz.org/ws/2/release-group").expect("fixed URL");
    url.query_pairs_mut()
        .append_pair(
            "query",
            &format!(
                "releasegroup:{} AND artist:{}",
                quote(&pair.album),
                quote(&pair.artist)
            ),
        )
        .append_pair("fmt", "json")
        .append_pair("limit", &SEARCH_LIMIT.to_string());
    url
}
fn canonical_uuid(s: &str) -> Option<String> {
    let parsed = Uuid::parse_str(s).ok()?;
    let canonical = parsed.hyphenated().to_string();
    (s == canonical && !parsed.is_nil()).then_some(canonical)
}

fn credit(row: &Value) -> Option<String> {
    let credits = row.get("artist-credit")?.as_array()?;
    if credits.is_empty() || credits.len() > 32 {
        return None;
    }
    let mut out = String::new();
    for (i, c) in credits.iter().enumerate() {
        let name = c.get("name")?.as_str()?;
        if !valid_name(name) {
            return None;
        }
        out.push_str(name);
        // Missing join phrases in multi-artist credit cannot be guessed.
        let join = match c.get("joinphrase") {
            Some(v) => v.as_str()?,
            None if i + 1 == credits.len() => "",
            None => return None,
        };
        if join.chars().any(char::is_control) {
            return None;
        }
        out.push_str(join);
        if out.len() > MAX_NAME {
            return None;
        }
    }
    Some(normalize(&out))
}

fn match_group(bytes: &[u8], pair: &Pair) -> Result<String, Outcome> {
    let doc: Value = serde_json::from_slice(bytes).map_err(|_| Outcome::Error)?;
    let rows = doc
        .get("release-groups")
        .and_then(Value::as_array)
        .ok_or(Outcome::Error)?;
    let count = doc
        .get("count")
        .and_then(Value::as_u64)
        .ok_or(Outcome::Error)?;
    // No accepting the first result when a result page was truncated.
    if doc.get("offset").and_then(Value::as_u64) != Some(0)
        || count != rows.len() as u64
        || rows.len() > SEARCH_LIMIT
    {
        return Err(Outcome::Ambiguous);
    }
    let mut matches = HashSet::new();
    for row in rows {
        let title = row
            .get("title")
            .and_then(Value::as_str)
            .ok_or(Outcome::Error)?;
        if normalize(title) != pair.album {
            continue;
        }
        // Same title but malformed credit cannot safely rule out a duplicate.
        let credited = credit(row).ok_or(Outcome::Ambiguous)?;
        if credited == pair.artist {
            let id = row
                .get("id")
                .and_then(Value::as_str)
                .and_then(canonical_uuid)
                .ok_or(Outcome::Error)?;
            matches.insert(id);
        }
    }
    match matches.len() {
        0 => Err(Outcome::Missing),
        1 => Ok(matches.into_iter().next().unwrap()),
        _ => Err(Outcome::Ambiguous),
    }
}

#[derive(Clone, Debug)]
struct ImageRef {
    release: String,
    image: String,
}
fn cover_reference(bytes: &[u8]) -> Result<ImageRef, Outcome> {
    let doc: Value = serde_json::from_slice(bytes).map_err(|_| Outcome::Error)?;
    // The group endpoint identifies the actual release from which artwork came.
    // This URL is parsed into an MBID only; it is never fetched.
    let path = doc
        .get("release")
        .and_then(Value::as_str)
        .ok_or(Outcome::Error)?;
    let release_url = Url::parse(path).map_err(|_| Outcome::Error)?;
    if release_url.host_str() != Some("musicbrainz.org")
        || !matches!(release_url.scheme(), "https" | "http")
        || !release_url.username().is_empty()
        || release_url.password().is_some()
        || release_url.port().is_some()
        || release_url.query().is_some()
        || release_url.fragment().is_some()
    {
        return Err(Outcome::Error);
    }
    let release = release_url
        .path()
        .strip_prefix("/release/")
        .and_then(canonical_uuid)
        .ok_or(Outcome::Error)?;
    let images = doc
        .get("images")
        .and_then(Value::as_array)
        .ok_or(Outcome::Error)?;
    let mut fronts = images.iter().filter(|i| {
        i.get("approved").and_then(Value::as_bool) == Some(true)
            && i.get("front").and_then(Value::as_bool) == Some(true)
    });
    let front = fronts.next().ok_or(Outcome::Missing)?;
    if fronts.next().is_some() {
        return Err(Outcome::Ambiguous);
    }
    let image = front
        .get("id")
        .and_then(Value::as_str)
        .ok_or(Outcome::Error)?;
    if image.is_empty() || image.len() > 24 || !image.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Outcome::Error);
    }
    Ok(ImageRef {
        release,
        image: image.to_owned(),
    })
}

fn caa_group_url(mbid: &str) -> Url {
    Url::parse(&format!("https://coverartarchive.org/release-group/{mbid}"))
        .expect("validated group UUID")
}
fn image_url(r: &ImageRef) -> Url {
    Url::parse(&format!(
        "https://coverartarchive.org/release/{}/{}-250.jpg",
        r.release, r.image
    ))
    .expect("validated release UUID/image ID")
}
fn safe_https(url: &Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.fragment().is_none()
}
fn archive_host(host: &str) -> bool {
    if host == "archive.org" || host == "s3.us.archive.org" {
        return true;
    }
    for suffix in [".us.archive.org", ".ca.archive.org", ".archive.org"] {
        if let Some(prefix) = host.strip_suffix(suffix) {
            if let Some(n) = prefix
                .strip_prefix("ia")
                .or_else(|| prefix.strip_prefix("dn"))
            {
                if !n.is_empty() && n.len() <= 12 && n.bytes().all(|x| x.is_ascii_digit()) {
                    return true;
                }
            }
        }
    }
    false
}
fn image_target_is_allowed(url: &Url, r: &ImageRef) -> bool {
    if !safe_https(url) || url.query().is_some() {
        return false;
    }
    if url.host_str() == Some("coverartarchive.org") {
        // The official thumbnail documentation includes both an endpoint
        // description without an extension and a request ending in .jpg.
        let stem = format!("/release/{}/{}-250", r.release, r.image);
        return url.path() == format!("{stem}.jpg")
            || url.path() == stem
            || url.path() == format!("{stem}/");
    }
    if !url.host_str().is_some_and(archive_host) {
        return false;
    }
    let segments: Vec<_> = match url.path_segments() {
        Some(p) => p.collect(),
        None => return false,
    };
    let item = format!("mbid-{}", r.release);
    let needle = format!("mbid-{}-{}", r.release, r.image);
    // Legacy S3 locations shown in official CAA documentation use exactly
    // two segments. Limit this shape to the documented storage hostname,
    // the selected item's release UUID, image ID and 250px JPEG variant.
    if url.host_str() == Some("s3.us.archive.org") && segments.len() == 2 {
        return segments[0] == item && segments[1] == format!("{needle}-250.jpg");
    }
    if segments.len() < 3
        || segments.len() > 8
        || segments.iter().any(|s| {
            s.is_empty()
                || !s
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
        })
        || segments[segments.len() - 2] != item
        || !matches!(segments[segments.len() - 3], "download" | "items")
    {
        return false;
    }
    let file = segments[segments.len() - 1];
    // Cover Art Archive has used both "-250" and "_thumb250" names.
    // Match the selected release and numeric image ID, not arbitrary files.
    [".jpg", ".jpeg", ".png", ".webp"].iter().any(|ext| {
        file == format!("{needle}-250{ext}") || file == format!("{needle}_thumb250{ext}")
    })
}
fn follow_image_redirect(current: &Url, loc: &str, r: &ImageRef) -> Option<Url> {
    if loc.len() > 2048 || loc.chars().any(char::is_control) {
        return None;
    }
    let mut url = current.join(loc).ok()?;
    // Documentation includes old http Location examples. Upgrade known
    // official hosts to HTTPS before any request; never transmit over HTTP.
    if url.scheme() == "http" && url.port().is_none() {
        url.set_scheme("https").ok()?;
    }
    image_target_is_allowed(&url, r).then_some(url)
}

/// Only the CAA group endpoint may redirect to JSON. First bind the
/// representative release named by the HTTPS CAA response to a canonical
/// UUID; verify its membership in the requested group before following it.
fn metadata_redirect_url(current: &Url, loc: &str) -> Option<Url> {
    if loc.len() > 2048 || loc.chars().any(char::is_control) {
        return None;
    }
    let mut url = current.join(loc).ok()?;
    if url.scheme() == "http" && url.port().is_none() {
        url.set_scheme("https").ok()?;
    }
    (safe_https(&url) && url.query().is_none()).then_some(url)
}
fn first_group_redirect(current: &Url, loc: &str, group: &str) -> Option<(Url, String)> {
    if current != &caa_group_url(group) {
        return None;
    }
    let url = metadata_redirect_url(current, loc)?;
    if url.host_str() != Some("archive.org") {
        return None;
    }
    let path: Vec<_> = url.path_segments()?.collect();
    if path.len() != 3 || path[0] != "download" || path[2] != "index.json" {
        return None;
    }
    let release = path[1].strip_prefix("mbid-").and_then(canonical_uuid)?;
    Some((url, release))
}
fn group_index_is_allowed(url: &Url, release: &str) -> bool {
    if !safe_https(url) || url.query().is_some() || canonical_uuid(release).is_none() {
        return false;
    }
    let item = format!("mbid-{release}");
    if url.host_str() == Some("archive.org") {
        return url.path() == format!("/download/{item}/index.json");
    }
    if url.host_str() == Some("s3.us.archive.org") {
        return url.path() == format!("/{item}/index.json");
    }
    if !url.host_str().is_some_and(archive_host) {
        return false;
    }
    let Some(path) = url.path_segments().map(|s| s.collect::<Vec<_>>()) else {
        return false;
    };
    // Internet Archive storage hosts add a numeric shard before 'items'.
    // Do not generalize to arbitrary /items/ paths or other filenames.
    path.len() == 4
        && !path[0].is_empty()
        && path[0].len() <= 8
        && path[0].bytes().all(|c| c.is_ascii_digit())
        && path[1] == "items"
        && path[2] == item
        && path[3] == "index.json"
}
fn release_proof_url(release: &str) -> Url {
    let mut url = Url::parse(&format!("https://musicbrainz.org/ws/2/release/{release}"))
        .expect("validated release UUID");
    url.query_pairs_mut()
        .append_pair("inc", "release-groups")
        .append_pair("fmt", "json");
    url
}
fn verify_release_group(bytes: &[u8], release: &str, group: &str) -> Result<(), Outcome> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| Outcome::Error)?;
    let actual_release = value
        .get("id")
        .and_then(Value::as_str)
        .and_then(canonical_uuid);
    let actual_group = value
        .get("release-group")
        .and_then(|g| g.get("id"))
        .and_then(Value::as_str)
        .and_then(canonical_uuid);
    if actual_release.as_deref() != Some(release) || actual_group.as_deref() != Some(group) {
        return Err(Outcome::Ambiguous);
    }
    Ok(())
}

enum Request<'a> {
    MusicBrainz(&'a Pair),
    ReleaseGroupProof(&'a str),
    GroupArt(&'a str),
    Thumbnail(&'a ImageRef),
}
trait Transport: Send + Sync {
    fn fetch(&self, request: Request<'_>, active: &dyn Fn() -> bool) -> Result<Vec<u8>, Outcome>;
}

struct HttpTransport {
    client: OnceLock<Result<Client, ()>>,
    circuit: Arc<ProviderCircuit>,
}
impl HttpTransport {
    fn new(circuit: Arc<ProviderCircuit>) -> Self {
        Self {
            client: OnceLock::new(),
            circuit,
        }
    }
    fn confirm_release_group(
        &self,
        release: &str,
        group: &str,
        active: &dyn Fn() -> bool,
    ) -> Result<(), Outcome> {
        if !active() {
            return Err(Outcome::Disabled);
        }
        let bytes = self.fetch(Request::ReleaseGroupProof(release), active)?;
        verify_release_group(&bytes, release, group)
    }
    fn client(&self) -> Result<&Client, Outcome> {
        self.client
            .get_or_init(|| {
                // Use the cross-platform Ring provider already available without CMake.
                // TLS certificate verification remains enabled; no PQ provider is selected.
                #[allow(deprecated)]
                let _ = rustls::crypto::ring::default_provider().install_default();
                Client::builder()
                    .user_agent(UA)
                    .https_only(true)
                    .no_proxy()
                    .referer(false)
                    .redirect(Policy::none())
                    .retry(reqwest::retry::never())
                    .connect_timeout(Duration::from_secs(4))
                    .timeout(Duration::from_secs(10))
                    .build()
                    .map_err(|_| ())
            })
            .as_ref()
            .map_err(|_| Outcome::Error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Provider {
    MusicBrainz,
    CoverArt,
}
impl Provider {
    fn name(self) -> &'static str {
        match self {
            Self::MusicBrainz => "musicbrainz",
            Self::CoverArt => "coverart",
        }
    }
    fn index(self) -> usize {
        match self {
            Self::MusicBrainz => 0,
            Self::CoverArt => 1,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PauseKind {
    RateLimited,
    Unavailable,
    Timeout,
    Connection,
    Http,
    StateError,
}
impl PauseKind {
    fn name(self) -> &'static str {
        match self {
            Self::RateLimited => "rate_limited",
            Self::Unavailable => "unavailable",
            Self::Timeout => "timeout",
            Self::Connection => "connection",
            Self::Http => "http",
            Self::StateError => "state_error",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Zone {
    Global,
    Ip,
    UserAgent,
    Unknown,
}
impl Zone {
    fn name(self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Ip => "ip",
            Self::UserAgent => "user_agent",
            Self::Unknown => "unknown",
        }
    }
    fn from_headers(headers: &header::HeaderMap) -> Self {
        // Only a fixed category is exposed. Never emit X-RateLimit-Who,
        // raw headers, URL, response body, or any personal identifiers.
        match headers
            .get("x-ratelimit-zone")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "global" => Self::Global,
            "ip" => Self::Ip,
            "user_agent" | "user-agent" | "useragent" | "ua" => Self::UserAgent,
            _ => Self::Unknown,
        }
    }
}
#[derive(Clone, Debug)]
struct Pause {
    provider: Provider,
    kind: PauseKind,
    http_status: Option<u16>,
    zone: Zone,
    retry_at: i64,
    // Monotonic time is authoritative for cooldown. An unrepresentably large
    // Retry-After is treated as a pause that cannot be resumed in this process.
    until: Option<Instant>,
}
impl Pause {
    fn value(&self) -> Value {
        json!({"provider":self.provider.name(),"kind":self.kind.name(),
            "httpStatus":self.http_status,"zone":self.zone.name(),"retryAt":self.retry_at})
    }
    fn restore(value: &Value) -> Result<Self, String> {
        let invalid = || "Invalid saved provider pause.".to_owned();
        let map = value.as_object().ok_or_else(invalid)?;
        // Only these five non-personal fields may survive a restart.
        if map.len() != 5 {
            return Err(invalid());
        }
        let provider = match map.get("provider").and_then(Value::as_str) {
            Some("musicbrainz") => Provider::MusicBrainz,
            Some("coverart") => Provider::CoverArt,
            _ => return Err(invalid()),
        };
        let kind = match map.get("kind").and_then(Value::as_str) {
            Some("rate_limited") => PauseKind::RateLimited,
            Some("unavailable") => PauseKind::Unavailable,
            Some("timeout") => PauseKind::Timeout,
            Some("connection") => PauseKind::Connection,
            Some("http") => PauseKind::Http,
            Some("state_error") => PauseKind::StateError,
            _ => return Err(invalid()),
        };
        let zone = match map.get("zone").and_then(Value::as_str) {
            Some("global") => Zone::Global,
            Some("ip") => Zone::Ip,
            Some("user_agent") => Zone::UserAgent,
            Some("unknown") => Zone::Unknown,
            _ => return Err(invalid()),
        };
        let http_status = match map.get("httpStatus").ok_or_else(invalid)? {
            Value::Null => None,
            v => Some(
                v.as_u64()
                    .and_then(|n| u16::try_from(n).ok())
                    .ok_or_else(invalid)?,
            ),
        };
        let valid_status = match kind {
            PauseKind::RateLimited => {
                http_status == Some(429) || (http_status == Some(503) && zone != Zone::Unknown)
            }
            PauseKind::Unavailable => matches!(http_status, Some(502 | 503 | 504)),
            PauseKind::Timeout => {
                http_status == Some(408) || (http_status.is_none() && zone == Zone::Unknown)
            }
            PauseKind::Connection | PauseKind::StateError => {
                http_status.is_none() && zone == Zone::Unknown
            }
            PauseKind::Http => matches!(http_status, Some(401 | 403 | 500..=501 | 505..=599)),
        };
        if !valid_status {
            return Err(invalid());
        }
        let retry_at = map
            .get("retryAt")
            .and_then(Value::as_i64)
            .filter(|n| *n > 0 && *n <= 8_640_000_000_000_000)
            .ok_or_else(invalid)?;
        let remaining = retry_at
            .saturating_sub(chrono::Utc::now().timestamp_millis())
            .max(0) as u64;
        Ok(Self {
            provider,
            kind,
            http_status,
            zone,
            retry_at,
            until: Instant::now().checked_add(Duration::from_millis(remaining)),
        })
    }
    fn ready(&self, now: Instant) -> bool {
        self.until.is_some_and(|deadline| deadline <= now)
    }
}
const MIN_PAUSE_SECONDS: u64 = 60;
fn retry_seconds(headers: &header::HeaderMap) -> u64 {
    let raw = headers
        .get(header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .map(str::trim);
    // Preserve server-specified durations above the minimum, including
    // HTTP-date, without shortening the server's requested cooldown.
    raw.and_then(|s| s.parse::<u64>().ok())
        .or_else(|| {
            raw.and_then(|s| chrono::DateTime::parse_from_rfc2822(s).ok())
                .map(|dt| {
                    let ms = (dt.with_timezone(&chrono::Utc) - chrono::Utc::now())
                        .num_milliseconds()
                        .max(0);
                    ms.saturating_add(999) as u64 / 1000
                })
        })
        .unwrap_or(MIN_PAUSE_SECONDS)
        .max(MIN_PAUSE_SECONDS)
}
#[derive(Default)]
struct CircuitState {
    mb_next: Option<Instant>,
    pauses: [Option<Pause>; 2],
}
impl CircuitState {
    fn current(&self) -> Option<&Pause> {
        self.pauses
            .iter()
            .flatten()
            .max_by_key(|pause| pause.retry_at)
    }
}
/// A provider outage applies to the entire process, not a particular
/// listening profile. Both providers are needed for a new album lookup.
/// Pauses are sticky: reaching the retry time alone does not send requests.
#[derive(Default)]
struct ProviderCircuit {
    state: Mutex<CircuitState>,
}
static APP_CIRCUIT: OnceLock<Arc<ProviderCircuit>> = OnceLock::new();
impl ProviderCircuit {
    fn current_pause(&self) -> Option<Value> {
        self.state
            .lock()
            .ok()
            .and_then(|s| s.current().map(Pause::value))
    }
    fn restore_pause(&self, value: &Value) -> Result<(), String> {
        let pause = Pause::restore(value)?;
        let mut state = self
            .state
            .lock()
            .map_err(|_| "Provider unavailable.".to_owned())?;
        let slot = &mut state.pauses[pause.provider.index()];
        // Startup recovery and repeated loading must not shorten an existing
        // rate-limit deadline even when the wall clock changes.
        if slot
            .as_ref()
            .is_none_or(|old| match (old.until, pause.until) {
                (None, Some(_)) => false,
                (Some(old), Some(new)) => new >= old,
                _ => true,
            })
        {
            *slot = Some(pause);
        }
        Ok(())
    }
    fn paused(&self) -> bool {
        self.state.lock().map_or(true, |s| s.current().is_some())
    }
    fn resume(&self) -> Option<Value> {
        let mut state = self.state.lock().ok()?;
        let now = Instant::now();
        if state.pauses.iter().flatten().any(|pause| !pause.ready(now)) {
            return state.current().map(Pause::value);
        }
        // Manual resume after all provider deadlines. Retain the actual
        // MusicBrainz spacing guard even when a pause is cleared.
        state.pauses = [None, None];
        None
    }
    fn open(
        &self,
        provider: Provider,
        kind: PauseKind,
        http_status: Option<u16>,
        zone: Zone,
        secs: u64,
    ) {
        let secs = secs.max(MIN_PAUSE_SECONDS);
        let now = Instant::now();
        let retry_at = chrono::Utc::now()
            .timestamp_millis()
            .saturating_add(secs.saturating_mul(1000).min(i64::MAX as u64) as i64)
            .min(8_640_000_000_000_000); // maximum representable JavaScript Date
        let pause = Pause {
            provider,
            kind,
            http_status,
            zone,
            retry_at,
            until: now.checked_add(Duration::from_secs(secs)),
        };
        if let Ok(mut state) = self.state.lock() {
            let slot = &mut state.pauses[provider.index()];
            // Concurrent/late responses may extend but never shorten pause.
            if slot
                .as_ref()
                .is_none_or(|old| match (old.until, pause.until) {
                    (None, Some(_)) => false,
                    (Some(old), Some(new)) => new >= old,
                    _ => true,
                })
            {
                *slot = Some(pause);
            }
        }
    }
    /// Determine whether an actual HTTP response signals provider-level
    /// failure. 404 remains a real missing result, not service downtime.
    fn http_failure(&self, provider: Provider, status: u16, headers: &header::HeaderMap) -> bool {
        let zone = Zone::from_headers(headers);
        let kind = match status {
            429 => PauseKind::RateLimited,
            503 if zone != Zone::Unknown => PauseKind::RateLimited,
            502 | 503 | 504 => PauseKind::Unavailable,
            408 => PauseKind::Timeout,
            401 | 403 | 500..=599 => PauseKind::Http,
            _ => return false,
        };
        self.open(provider, kind, Some(status), zone, retry_seconds(headers));
        true
    }
    fn transport_failure(&self, provider: Provider, timed_out: bool) {
        self.open(
            provider,
            if timed_out {
                PauseKind::Timeout
            } else {
                PauseKind::Connection
            },
            None,
            Zone::Unknown,
            MIN_PAUSE_SECONDS,
        );
    }
    fn before_request(&self, provider: Provider, active: &dyn Fn() -> bool) -> Result<(), Outcome> {
        loop {
            if !active() {
                return Err(Outcome::Disabled);
            }
            let mut state = self.state.lock().map_err(|_| Outcome::Error)?;
            if state.current().is_some() {
                return Err(Outcome::Deferred);
            }
            let now = Instant::now();
            if provider == Provider::MusicBrainz {
                if let Some(next) = state.mb_next.filter(|time| *time > now) {
                    drop(state);
                    thread::sleep((next - now).min(Duration::from_millis(50)));
                    continue;
                }
                state.mb_next = Some(now + RATE_SPACING);
            }
            return Ok(());
        }
    }
}
fn io_timed_out(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::TimedOut
        || error
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<reqwest::Error>())
            .is_some_and(reqwest::Error::is_timeout)
}
#[cfg(test)]
fn read_bounded(
    reader: impl Read,
    max: usize,
    active: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Outcome> {
    read_bounded_with_io(reader, max, active, &|_| {})
}
fn read_bounded_with_io(
    mut reader: impl Read,
    max: usize,
    active: &dyn Fn() -> bool,
    on_io: &dyn Fn(&std::io::Error),
) -> Result<Vec<u8>, Outcome> {
    let mut result = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        if !active() {
            return Err(Outcome::Disabled);
        }
        let len = reader.read(&mut chunk).map_err(|err| {
            on_io(&err);
            if active() {
                Outcome::Error
            } else {
                Outcome::Disabled
            }
        })?;
        if len == 0 {
            return Ok(result);
        }
        if len > max.saturating_sub(result.len()) {
            return Err(Outcome::Error);
        }
        result.extend_from_slice(&chunk[..len]);
    }
}
impl Transport for HttpTransport {
    fn fetch(&self, request: Request<'_>, active: &dyn Fn() -> bool) -> Result<Vec<u8>, Outcome> {
        let (mut url, is_mb, image_ref, group_id) = match request {
            Request::MusicBrainz(pair) => (group_url(pair), true, None, None),
            Request::ReleaseGroupProof(id) => (release_proof_url(id), true, None, None),
            Request::GroupArt(id) => (caa_group_url(id), false, None, Some(id)),
            Request::Thumbnail(r) => (image_url(r), false, Some(r), None),
        };
        let mut verified_release: Option<String> = None;
        let is_image = image_ref.is_some();
        let max = if is_image { MAX_INPUT_BYTES } else { MAX_JSON };
        if !active() {
            return Err(Outcome::Disabled);
        }
        let provider = if is_mb {
            Provider::MusicBrainz
        } else {
            Provider::CoverArt
        };
        if self.circuit.paused() {
            return Err(Outcome::Deferred);
        }
        let client = self.client().map_err(|status| {
            self.circuit.transport_failure(provider, false);
            status
        })?;
        // Reject redirects for MusicBrainz metadata. CAA group JSON may
        // follow only the official representative release's verified index.
        // Every image or index hop is separately checked against its target.
        for hop in 0..=4 {
            if !safe_https(&url) || image_ref.is_some_and(|r| !image_target_is_allowed(&url, r)) {
                return Err(Outcome::Error);
            }
            if !is_image {
                let allowed_target = if let Some(id) = group_id {
                    match verified_release.as_deref() {
                        Some(release) => group_index_is_allowed(&url, release),
                        None => url == caa_group_url(id),
                    }
                } else {
                    is_mb && url.host_str() == Some("musicbrainz.org")
                };
                if !allowed_target {
                    return Err(Outcome::Error);
                }
            }
            self.circuit.before_request(provider, active)?;
            if !active() {
                return Err(Outcome::Disabled);
            }
            let mut response = client
                .get(url.clone())
                .header(
                    header::ACCEPT,
                    if is_image {
                        "image/jpeg,image/png,image/webp"
                    } else {
                        "application/json"
                    },
                )
                .header(header::ACCEPT_ENCODING, "identity")
                .send()
                .map_err(|err| {
                    self.circuit.transport_failure(provider, err.is_timeout());
                    if active() {
                        Outcome::Error
                    } else {
                        Outcome::Disabled
                    }
                })?;
            let status = response.status().as_u16();
            // Record real provider restrictions even if the original profile
            // was concurrently disabled. No response body or art is retained.
            if self
                .circuit
                .http_failure(provider, status, response.headers())
            {
                return Err(if active() {
                    Outcome::Error
                } else {
                    Outcome::Disabled
                });
            }
            if !active() {
                return Err(Outcome::Disabled);
            }
            match status {
                404 => return Err(Outcome::Missing),
                301 | 302 | 303 | 307 | 308 if hop < 4 && (is_image || group_id.is_some()) => {
                    let location = response
                        .headers()
                        .get(header::LOCATION)
                        .and_then(|v| v.to_str().ok())
                        .ok_or(Outcome::Error)?;
                    if let Some(r) = image_ref {
                        url = follow_image_redirect(&url, location, r).ok_or(Outcome::Error)?;
                    } else if let Some(id) = group_id {
                        if let Some(release) = verified_release.as_deref() {
                            let candidate =
                                metadata_redirect_url(&url, location).ok_or(Outcome::Error)?;
                            if !group_index_is_allowed(&candidate, release) {
                                return Err(Outcome::Error);
                            }
                            url = candidate;
                        } else {
                            let (candidate, release) =
                                first_group_redirect(&url, location, id).ok_or(Outcome::Error)?;
                            // The CAA redirect names a candidate release, not
                            // authority to access arbitrary Archive files.
                            // Prove the release-group relation via official MB
                            // before requesting the candidate's index JSON.
                            self.confirm_release_group(&release, id, active)?;
                            verified_release = Some(release);
                            url = candidate;
                        }
                    } else {
                        return Err(Outcome::Error);
                    }
                    continue;
                }
                200 => {}
                _ => return Err(Outcome::Error),
            }
            let mime = response
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.split(';').next())
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            let mime_ok = if is_image {
                matches!(
                    mime.as_str(),
                    "image/jpeg" | "image/png" | "image/webp" | "application/octet-stream"
                )
            } else {
                mime == "application/json"
            };
            if !mime_ok
                || response.content_length().is_some_and(|n| n > max as u64)
                || response
                    .headers()
                    .get(header::CONTENT_ENCODING)
                    .is_some_and(|v| v.as_bytes() != b"identity")
            {
                return Err(Outcome::Error);
            }
            let bytes = read_bounded_with_io(&mut response, max, active, &|error| {
                self.circuit
                    .transport_failure(provider, io_timed_out(error));
            })?;
            if let Some(id) = group_id {
                let cover = cover_reference(&bytes)?;
                if let Some(release) = verified_release.as_deref() {
                    if cover.release != release {
                        return Err(Outcome::Ambiguous);
                    }
                } else {
                    // Also bind a direct JSON group response to the requested
                    // group's release relation before fetching any image.
                    self.confirm_release_group(&cover.release, id, active)?;
                }
            }
            return Ok(bytes);
        }
        Err(Outcome::Error)
    }
}

fn fetch_art(
    transport: &dyn Transport,
    raw: &Pair,
    pair: &Pair,
    active: &dyn Fn() -> bool,
) -> Outcome {
    let result = (|| {
        let metadata = transport.fetch(Request::MusicBrainz(raw), active)?;
        let mbid = match_group(&metadata, pair)?;
        if !active() {
            return Err(Outcome::Disabled);
        }
        let metadata = transport.fetch(Request::GroupArt(&mbid), active)?;
        let cover = cover_reference(&metadata)?;
        if !active() {
            return Err(Outcome::Disabled);
        }
        let bytes = transport.fetch(Request::Thumbnail(&cover), active)?;
        if !active() {
            return Err(Outcome::Disabled);
        }
        let png = sanitize_thumbnail(bytes).map_err(|_| Outcome::Error)?;
        Ok(Outcome::Found {
            mbid,
            data: format!("data:image/png;base64,{}", STANDARD.encode(png)),
        })
    })();
    if !active() {
        return Outcome::Disabled;
    }
    result.unwrap_or_else(|status| status)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct CacheKey {
    profile: String,
    pair: Pair,
}
struct Entry {
    value: Outcome,
    at: Instant,
}
#[derive(Default)]
struct Cache {
    entries: HashMap<CacheKey, Entry>,
    generations: HashMap<String, u64>,
}
impl Cache {
    fn generation(&self, profile: &str) -> u64 {
        self.generations.get(profile).copied().unwrap_or(0)
    }
    fn purge(&mut self) {
        self.entries.retain(|_, e| e.at.elapsed() < e.value.ttl());
    }
    fn add(&mut self, key: CacheKey, value: Outcome) {
        // Status 'error' always denotes a real failed attempt in this
        // response. Unattempted (deferred) and failed items are never inserted
        // as negative artwork matches or returned from the cache.
        if !matches!(
            value,
            Outcome::Found { .. } | Outcome::Missing | Outcome::Ambiguous
        ) {
            return;
        }
        self.purge();
        self.entries.insert(
            key,
            Entry {
                value,
                at: Instant::now(),
            },
        );
        while self.entries.len() > MAX_ENTRIES
            || self
                .entries
                .values()
                .map(|e| e.value.bytes())
                .sum::<usize>()
                > MAX_CACHE_BYTES
        {
            let oldest = self
                .entries
                .iter()
                .min_by_key(|(_, e)| e.at)
                .map(|(k, _)| k.clone());
            match oldest {
                Some(k) => {
                    self.entries.remove(&k);
                }
                None => break,
            }
        }
    }
}
/// This state is shared by native command workers. It stores only transient
/// bounded data; profile names never travel through Transport.
pub struct OnlineArtwork {
    cache: Mutex<Cache>,
    /// One deduplicating fetch gate, released between albums. No duplicate
    /// concurrent external requests, and cancellation never needs this gate.
    gate: Mutex<()>,
    transport: Box<dyn Transport>,
    circuit: Arc<ProviderCircuit>,
}
impl OnlineArtwork {
    pub fn new() -> Self {
        let circuit = APP_CIRCUIT.get_or_init(Default::default).clone();
        Self::with_circuit(Box::new(HttpTransport::new(circuit.clone())), circuit)
    }
    #[cfg(test)]
    fn with_transport(transport: Box<dyn Transport>) -> Self {
        Self::with_circuit(transport, Arc::new(ProviderCircuit::default()))
    }
    fn with_circuit(transport: Box<dyn Transport>, circuit: Arc<ProviderCircuit>) -> Self {
        Self {
            cache: Mutex::new(Cache::default()),
            gate: Mutex::new(()),
            transport,
            circuit,
        }
    }
    pub fn current_pause(&self) -> Option<Value> {
        self.circuit.current_pause()
    }
    /// Restore only the fixed public provider status from private app storage.
    pub fn restore_pause(&self, value: &Value) -> Result<(), String> {
        self.circuit.restore_pause(value)
    }
    /// Deliberate UI action only. Before the deadline this changes nothing.
    pub fn resume(&self) -> Option<Value> {
        self.circuit.resume()
    }
    pub fn clear_profile(&self, profile: &str) {
        if let Ok(mut state) = self.cache.lock() {
            state.entries.retain(|key, _| key.profile != profile);
            let generation = state.generations.entry(profile.to_owned()).or_default();
            *generation = generation.wrapping_add(1);
        }
    }
    pub fn lookup(
        &self,
        profile: &str,
        keys: &[ArtworkKey],
        allowed: &AtomicBool,
    ) -> Result<Value, String> {
        self.lookup_impl(profile, keys, allowed, false)
    }
    /// A cache-only read is safe while waiting for a provider recovery. It does
    /// not even acquire the fetch gate, let alone contact a provider.
    pub fn lookup_cached(
        &self,
        profile: &str,
        keys: &[ArtworkKey],
        allowed: &AtomicBool,
    ) -> Result<Value, String> {
        self.lookup_impl(profile, keys, allowed, true)
    }
    fn lookup_impl(
        &self,
        profile: &str,
        keys: &[ArtworkKey],
        allowed: &AtomicBool,
        cached_only: bool,
    ) -> Result<Value, String> {
        if keys.len() > MAX_KEYS {
            return Err("Too many artwork keys.".into());
        }
        if profile.is_empty() || profile.len() > 2048 {
            return Err("Invalid artwork profile.".into());
        }
        let generation = self
            .cache
            .lock()
            .map_err(|_| "Artwork unavailable.")?
            .generation(profile);
        let active = || {
            allowed.load(Ordering::Acquire)
                && self
                    .cache
                    .lock()
                    .is_ok_and(|s| s.generation(profile) == generation)
        };
        let mut results = Vec::with_capacity(keys.len());
        for key in keys {
            let outcome = if cached_only {
                self.cached_one(profile, key, generation, &active)
            } else {
                self.one(profile, key, generation, &active)
            };
            results.push(outcome.response(key));
        }
        // Revoke the *whole* response if cancellation happened midway through
        // the batch; a cached or earlier-completed image must not slip through.
        let pause = if active() {
            self.current_pause()
        } else {
            results = keys.iter().map(|k| Outcome::Disabled.response(k)).collect();
            None
        };
        Ok(json!({"items":results,"pause":pause}))
    }
    fn cached_one(
        &self,
        profile: &str,
        key: &ArtworkKey,
        generation: u64,
        active: &dyn Fn() -> bool,
    ) -> Outcome {
        if !active() {
            return Outcome::Disabled;
        }
        let Some((_, pair)) = Pair::from_key(key) else {
            return Outcome::Missing;
        };
        let cache_key = CacheKey {
            profile: profile.to_owned(),
            pair,
        };
        let mut cache = match self.cache.lock() {
            Ok(cache) => cache,
            Err(_) => return Outcome::Deferred,
        };
        cache.purge();
        if cache.generation(profile) != generation {
            return Outcome::Disabled;
        }
        cache
            .entries
            .get(&cache_key)
            .map(|entry| entry.value.clone())
            .unwrap_or(Outcome::Deferred)
    }
    fn one(
        &self,
        profile: &str,
        key: &ArtworkKey,
        generation: u64,
        active: &dyn Fn() -> bool,
    ) -> Outcome {
        if !active() {
            return Outcome::Disabled;
        }
        let Some((raw, pair)) = Pair::from_key(key) else {
            return Outcome::Missing;
        };
        let cache_key = CacheKey {
            profile: profile.to_owned(),
            pair: pair.clone(),
        };
        // Poll only the small worker gate, not any remote source. Revocation
        // can interrupt this queue without waiting for a pending HTTP timeout.
        let _guard = loop {
            if !active() {
                return Outcome::Disabled;
            }
            match self.gate.try_lock() {
                Ok(g) => break g,
                Err(TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(30)),
                Err(TryLockError::Poisoned(_)) => return Outcome::Error,
            }
        };
        if !active() {
            return Outcome::Disabled;
        }
        {
            let mut cache = match self.cache.lock() {
                Ok(c) => c,
                Err(_) => return Outcome::Error,
            };
            cache.purge();
            if cache.generation(profile) != generation {
                return Outcome::Disabled;
            }
            if let Some(entry) = cache.entries.get(&cache_key) {
                return entry.value.clone();
            }
        }
        // Cached success and proven non-matches remain visible during a
        // provider pause. New albums wait without being marked as failed.
        if self.circuit.paused() {
            return Outcome::Deferred;
        }
        let value = fetch_art(self.transport.as_ref(), &raw, &pair, active);
        if !active() {
            return Outcome::Disabled;
        }
        if let Ok(mut cache) = self.cache.lock() {
            if cache.generation(profile) != generation {
                return Outcome::Disabled;
            }
            cache.add(cache_key, value.clone());
        } else {
            return Outcome::Error;
        }
        value
    }
}
impl Default for OnlineArtwork {
    fn default() -> Self {
        Self::new()
    }
}
