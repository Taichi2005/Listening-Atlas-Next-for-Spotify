use super::*;
use std::sync::{atomic::AtomicUsize, Arc, Barrier};

const GROUP: &str = "11111111-1111-4111-8111-111111111111";
const GROUP2: &str = "22222222-2222-4222-8222-222222222222";
const RELEASE: &str = "33333333-3333-4333-8333-333333333333";
const ART_ID: &str = "123456789";
fn pair() -> Pair {
    Pair {
        artist: "imaginary musician".into(),
        album: "imaginary album".into(),
    }
}
fn key() -> ArtworkKey {
    ArtworkKey {
        track: Some("spotify:track:AAAAAAAAAAAAAAAAAAAAAA".into()),
        artist: Some("Imaginary Musician".into()),
        album: Some("Imaginary Album".into()),
    }
}
fn row(id: &str, artist: &str, title: &str) -> Value {
    json!({"id":id,"title":title,"artist-credit":[{"name":artist,"joinphrase":""}]})
}
fn search(rows: Vec<Value>, count: usize) -> Vec<u8> {
    serde_json::to_vec(&json!({"count":count,"offset":0,"release-groups":rows})).unwrap()
}
fn album() -> Vec<u8> {
    search(vec![row(GROUP, "Imaginary Musician", "Imaginary Album")], 1)
}
fn cover() -> Vec<u8> {
    serde_json::to_vec(&json!({
        "release":format!("https://musicbrainz.org/release/{RELEASE}"),
        "images":[{"front":true,"approved":true,"id":ART_ID,"types":["Front"]}]
    }))
    .unwrap()
}
fn sample_png() -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    let image = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        12,
        12,
        image::Rgba([22, 110, 160, 255]),
    ));
    image.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}
#[derive(Default)]
struct Mock {
    calls: Arc<AtomicUsize>,
    missing: bool,
}
impl Transport for Mock {
    fn fetch(&self, request: Request<'_>, active: &dyn Fn() -> bool) -> Result<Vec<u8>, Outcome> {
        if !active() {
            return Err(Outcome::Disabled);
        }
        self.calls.fetch_add(1, Ordering::SeqCst);
        match request {
            Request::MusicBrainz(p) => {
                assert_eq!(p.artist, "Imaginary Musician");
                assert_eq!(p.album, "Imaginary Album");
                if self.missing {
                    Err(Outcome::Missing)
                } else {
                    Ok(album())
                }
            }
            Request::ReleaseGroupProof(_) => panic!("proof is checked inside HTTP transport"),
            Request::GroupArt(id) => {
                assert_eq!(id, GROUP);
                Ok(cover())
            }
            Request::Thumbnail(r) => {
                assert_eq!(r.release, RELEASE);
                assert_eq!(r.image, ART_ID);
                Ok(sample_png())
            }
        }
    }
}
fn lookup(
    state: &OnlineArtwork,
    profile: &str,
    keys: &[ArtworkKey],
    allowed: &AtomicBool,
) -> Value {
    state.lookup(profile, keys, allowed).unwrap()
}

#[test]
fn exact_group_and_no_other_release() {
    let p = pair();
    assert_eq!(match_group(&album(), &p), Ok(GROUP.to_owned()));
    assert_eq!(
        match_group(
            &search(
                vec![
                    row(GROUP, "Imaginary Musician", "Imaginary Album"),
                    row(GROUP2, "Imaginary Musician", "Imaginary Album (Deluxe)")
                ],
                2
            ),
            &p
        ),
        Ok(GROUP.to_owned())
    );
    assert_eq!(
        match_group(
            &search(vec![row(GROUP2, "Other Musician", "Imaginary Album"),], 1),
            &p
        ),
        Err(Outcome::Missing)
    );
    assert_eq!(
        match_group(
            &search(
                vec![
                    row(GROUP, "Imaginary Musician", "Imaginary Album"),
                    row(GROUP2, "Imaginary Musician", "Imaginary Album")
                ],
                2
            ),
            &p
        ),
        Err(Outcome::Ambiguous)
    );
}
#[test]
fn exact_combined_credit_and_nfc_only() {
    let mut r = row(GROUP, "unused", "Cafe\u{301}   Live");
    r["artist-credit"] = json!([
        {"name":"Fictitious Ａ", "joinphrase":" & "},
        {"name":"Second","joinphrase":""}
    ]);
    let p = Pair {
        artist: normalize("Fictitious Ａ & SECOND"),
        album: normalize("Café Live"),
    };
    assert_eq!(
        match_group(&search(vec![r.clone()], 1), &p),
        Ok(GROUP.to_owned())
    );
    let other = Pair {
        artist: normalize("Fictitious A & SECOND"),
        album: p.album.clone(),
    };
    assert_eq!(
        match_group(&search(vec![r.clone()], 1), &other),
        Err(Outcome::Missing)
    );
    r["artist-credit"][0]
        .as_object_mut()
        .unwrap()
        .remove("joinphrase");
    assert_eq!(
        match_group(&search(vec![r], 1), &p),
        Err(Outcome::Ambiguous)
    );
}
#[test]
fn truncated_or_invalid_search_cannot_guess() {
    let rows = vec![row(GROUP, "Imaginary Musician", "Imaginary Album")];
    assert_eq!(
        match_group(&search(rows.clone(), 101), &pair()),
        Err(Outcome::Ambiguous)
    );
    assert_eq!(match_group(b"{}", &pair()), Err(Outcome::Error));
    assert_eq!(
        match_group(
            &search(
                vec![row(
                    "../not-a-uuid",
                    "Imaginary Musician",
                    "Imaginary Album"
                )],
                1
            ),
            &pair()
        ),
        Err(Outcome::Error)
    );
    assert_eq!(
        match_group(&search(vec![], 0), &pair()),
        Err(Outcome::Missing)
    );
}
#[test]
fn quoted_names_not_request_or_query_injection() {
    let p = Pair {
        artist: "Artist \" ) OR *:*".into(),
        album: "Album & fmt=xml ? /".into(),
    };
    let url = group_url(&p);
    let q: HashMap<_, _> = url.query_pairs().into_owned().collect();
    assert_eq!(q.len(), 3);
    assert_eq!(
        q.get("query").unwrap(),
        &format!(
            "releasegroup:{} AND artist:{}",
            quote(&p.album),
            quote(&p.artist)
        )
    );
    assert_eq!(q.get("fmt").unwrap(), "json");
    assert!(q["query"].contains("\\\""));
    assert!(q["query"].contains("\\*\\:\\*"));
    assert_eq!(url.host_str(), Some("musicbrainz.org"));
    for bad in [
        "",
        "spotify:album:AAAAAAAAAAAAAAAAAAAAAA",
        "https://private.invalid",
        "C:\\personal\\private",
        "\\\\server\\share",
        "name\nother",
        "file:C:/personal/private",
        "FILE:/home/private",
        "/home/private/album.jpg",
        "~/private/album.jpg",
        "synthetic@example.invalid",
        "Artist <synthetic@example.invalid>",
        "127.0.0.1",
        "192.168.001.001",
        "::1",
        "[2001:db8::1]",
    ] {
        assert!(!valid_name(bad), "{bad:?}");
    }
}
#[test]
fn caa_requires_approved_front_and_canonical_release() {
    let r = cover_reference(&cover()).unwrap();
    assert_eq!(r.release, RELEASE);
    assert_eq!(r.image, ART_ID);
    let rejected = json!({"release":format!("https://musicbrainz.org/release/{RELEASE}"),
        "images":[{"font":true,"approved":true,"id":ART_ID},{"front":true,"approved":false,"id":ART_ID}]});
    assert_eq!(
        cover_reference(&serde_json::to_vec(&rejected).unwrap()).unwrap_err(),
        Outcome::Missing
    );
    let wrong = json!({"release":format!("https://evil.invalid/release/{RELEASE}"),
        "images":[{"front":true,"approved":true,"id":ART_ID}]});
    assert_eq!(
        cover_reference(&serde_json::to_vec(&wrong).unwrap()).unwrap_err(),
        Outcome::Error
    );
    let amb = json!({"release":format!("https://musicbrainz.org/release/{RELEASE}"),
        "images":[{"front":true,"approved":true,"id":"1"},{"front":true,"approved":true,"id":"2"}]});
    assert_eq!(
        cover_reference(&serde_json::to_vec(&amb).unwrap()).unwrap_err(),
        Outcome::Ambiguous
    );
}
#[test]
fn redirects_are_release_and_thumbnail_bound() {
    let r = ImageRef {
        release: RELEASE.into(),
        image: ART_ID.into(),
    };
    let first = image_url(&r);
    assert!(image_target_is_allowed(&first, &r));
    assert_eq!(first.path(), format!("/release/{RELEASE}/{ART_ID}-250.jpg"));
    let path = format!("mbid-{RELEASE}/mbid-{RELEASE}-{ART_ID}_thumb250.jpg");
    for u in [
        format!("https://archive.org/download/{path}"),
        format!("https://ia800123.us.archive.org/6/items/{path}"),
        format!("https://dn123.ca.archive.org/4/items/{path}"),
        format!("http://archive.org/download/{path}"),
        format!("https://s3.us.archive.org/mbid-{RELEASE}/mbid-{RELEASE}-{ART_ID}-250.jpg"),
        format!("http://s3.us.archive.org/mbid-{RELEASE}/mbid-{RELEASE}-{ART_ID}-250.jpg"),
        format!("https://coverartarchive.org/release/{RELEASE}/{ART_ID}-250"),
        format!("https://coverartarchive.org/release/{RELEASE}/{ART_ID}-250.jpg"),
    ] {
        assert_eq!(
            follow_image_redirect(&first, &u, &r).unwrap().scheme(),
            "https",
            "{u}"
        );
    }
    for u in [
        format!("https://archive.org.evil.invalid/download/{path}"),
        format!("https://example.archive.org/download/{path}"),
        format!("https://archive.org@evil.invalid/download/{path}"),
        format!("https://evil@archive.org/download/{path}"),
        format!("https://archive.org:81/download/{path}"),
        format!("https://127.0.0.1/download/{path}"),
        format!("https://archive.org/download/{path}?untrusted=x"),
        format!("https://archive.org/download/{path}#fragment"),
        format!("https://archive.org/download/mbid-{RELEASE}/mbid-{RELEASE}-999_thumb250.jpg"),
        format!("https://archive.org/download/mbid-{RELEASE}/mbid-{RELEASE}-{ART_ID}.jpg"),
        format!("https://coverartarchive.org/release/{GROUP2}/front-250"),
        format!("https://coverartarchive.org/release/{RELEASE}/{ART_ID}-500.jpg"),
        format!("https://coverartarchive.org/release/{GROUP2}/{ART_ID}-250.jpg"),
        format!("https://coverartarchive.org/release/{RELEASE}/999-250.jpg"),
        format!("https://s3.us.archive.org/mbid-{RELEASE}/mbid-{RELEASE}-{ART_ID}-500.jpg"),
        format!("https://s3.us.archive.org/mbid-{RELEASE}/mbid-{GROUP2}-{ART_ID}-250.jpg"),
        format!("https://s3.us.archive.org/mbid-{GROUP2}/mbid-{RELEASE}-{ART_ID}-250.jpg"),
        format!("https://s3.us.archive.org/mbid-{RELEASE}/mbid-{RELEASE}-999-250.jpg"),
        format!("https://archive.org/mbid-{RELEASE}/mbid-{RELEASE}-{ART_ID}-250.jpg"),
    ] {
        assert!(follow_image_redirect(&first, &u, &r).is_none(), "{u}");
    }
}
#[test]
fn group_json_redirect_requires_verified_release() {
    let group = caa_group_url(GROUP);
    let legit = format!("https://archive.org/download/mbid-{RELEASE}/index.json");
    let (index, release) = first_group_redirect(&group, &legit, GROUP).unwrap();
    assert_eq!(release, RELEASE);
    assert!(group_index_is_allowed(&index, RELEASE));
    assert!(group_index_is_allowed(
        &Url::parse(&format!(
            "https://ia800123.us.archive.org/7/items/mbid-{RELEASE}/index.json"
        ))
        .unwrap(),
        RELEASE
    ));
    assert!(group_index_is_allowed(
        &Url::parse(&format!(
            "https://s3.us.archive.org/mbid-{RELEASE}/index.json"
        ))
        .unwrap(),
        RELEASE
    ));
    assert!(first_group_redirect(&group, &legit, GROUP2).is_none());
    for bad in [
        format!("https://archive.org.evil.invalid/download/mbid-{RELEASE}/index.json"),
        format!("https://archive.org/download/mbid-{RELEASE}/index.json?x=y"),
        format!("https://archive.org/download/mbid-{RELEASE}/index.json#x"),
        format!("https://archive.org/download/mbid-{RELEASE}/malicious.json"),
        format!("https://archive.org/download/mbid-{RELEASE}/image.jpg"),
        "https://archive.org/download/mbid-not-a-uuid/index.json".into(),
        format!("https://127.0.0.1/download/mbid-{RELEASE}/index.json"),
        format!("https://ia800123.us.archive.org/7/items/mbid-{RELEASE}/index.json"),
    ] {
        assert!(first_group_redirect(&group, &bad, GROUP).is_none(), "{bad}");
    }
    for bad in [
        format!("https://archive.org/download/mbid-{GROUP2}/index.json"),
        format!("https://ia800123.us.archive.org/7/items/mbid-{GROUP2}/index.json"),
        format!("https://ia800123.us.archive.org/7/items/mbid-{RELEASE}/not-index.json"),
        format!("https://ia800123.us.archive.org/not-numeric/items/mbid-{RELEASE}/index.json"),
        format!("https://s3.us.archive.org/mbid-{GROUP2}/index.json"),
        format!("https://example.archive.org/7/items/mbid-{RELEASE}/index.json"),
    ] {
        assert!(
            !group_index_is_allowed(&Url::parse(&bad).unwrap(), RELEASE),
            "{bad}"
        );
    }
}
#[test]
fn release_group_proof_rejects_mismatched_ids() {
    let proof = release_proof_url(RELEASE);
    assert_eq!(proof.path(), format!("/ws/2/release/{RELEASE}"));
    assert_eq!(proof.host_str(), Some("musicbrainz.org"));
    let query: HashMap<_, _> = proof.query_pairs().into_owned().collect();
    assert_eq!(query.get("inc").unwrap(), "release-groups");
    assert_eq!(query.get("fmt").unwrap(), "json");
    let good = json!({"id":RELEASE,"release-group":{"id":GROUP}});
    assert_eq!(
        verify_release_group(&serde_json::to_vec(&good).unwrap(), RELEASE, GROUP),
        Ok(())
    );
    let wrong = json!({"id":RELEASE,"release-group":{"id":GROUP2}});
    assert_eq!(
        verify_release_group(&serde_json::to_vec(&wrong).unwrap(), RELEASE, GROUP),
        Err(Outcome::Ambiguous)
    );
    let wrong = json!({"id":GROUP2,"release-group":{"id":GROUP}});
    assert_eq!(
        verify_release_group(&serde_json::to_vec(&wrong).unwrap(), RELEASE, GROUP),
        Err(Outcome::Ambiguous)
    );
    assert_eq!(
        verify_release_group(b"{}", RELEASE, GROUP),
        Err(Outcome::Ambiguous)
    );
}
#[test]
fn bounded_read_and_invalid_image() {
    let yes = || true;
    assert_eq!(read_bounded(&b"abc"[..], 3, &yes).unwrap(), b"abc");
    assert_eq!(read_bounded(&b"abcd"[..], 3, &yes), Err(Outcome::Error));
    assert_eq!(
        read_bounded(&b"abc"[..], 3, &|| false),
        Err(Outcome::Disabled)
    );
    struct BrokenArt;
    impl Transport for BrokenArt {
        fn fetch(&self, request: Request<'_>, _: &dyn Fn() -> bool) -> Result<Vec<u8>, Outcome> {
            Ok(match request {
                Request::MusicBrainz(_) => album(),
                Request::ReleaseGroupProof(_) => panic!("proof is checked inside HTTP transport"),
                Request::GroupArt(_) => cover(),
                Request::Thumbnail(_) => b"<html>not image</html>".to_vec(),
            })
        }
    }
    assert_eq!(
        fetch_art(&BrokenArt, &pair(), &pair(), &yes),
        Outcome::Error
    );
}
#[test]
fn no_network_when_disabled_or_incomplete() {
    let mock = Mock::default();
    let calls = mock.calls.clone();
    let state = OnlineArtwork::with_transport(Box::new(mock));
    let allowed = AtomicBool::new(false);
    assert_eq!(
        lookup(&state, "synthetic profile", &[key()], &allowed)["items"][0]["status"],
        "disabled"
    );
    allowed.store(true, Ordering::SeqCst);
    let mut k = key();
    k.album = None;
    assert_eq!(
        lookup(&state, "synthetic profile", &[k], &allowed)["items"][0]["status"],
        "missing"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
#[test]
fn cache_profile_isolation_and_revocation() {
    let mock = Mock::default();
    let calls = mock.calls.clone();
    let state = OnlineArtwork::with_transport(Box::new(mock));
    let allowed = AtomicBool::new(true);
    let keys = [key(), key()];
    let a = lookup(&state, "A", &keys, &allowed);
    assert_eq!(a["items"][0]["status"], "found");
    assert!(a["items"][0]["data"]
        .as_str()
        .unwrap()
        .starts_with("data:image/png;base64,"));
    assert_eq!(a["items"][0]["mbid"], GROUP);
    assert_eq!(a["items"][0], a["items"][1]);
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    let _ = lookup(&state, "B", &keys, &allowed);
    assert_eq!(calls.load(Ordering::SeqCst), 6);
    state.clear_profile("A");
    allowed.store(false, Ordering::SeqCst);
    assert_eq!(
        lookup(&state, "A", &keys, &allowed)["items"][0]["status"],
        "disabled"
    );
    allowed.store(true, Ordering::SeqCst);
    let _ = lookup(&state, "B", &keys, &allowed);
    assert_eq!(calls.load(Ordering::SeqCst), 6);
    let _ = lookup(&state, "A", &keys, &allowed);
    assert_eq!(calls.load(Ordering::SeqCst), 9);
}
#[test]
fn failure_cache_expires_and_capacity_is_bounded() {
    let mock = Mock {
        missing: true,
        ..Default::default()
    };
    let calls = mock.calls.clone();
    let state = OnlineArtwork::with_transport(Box::new(mock));
    let allowed = AtomicBool::new(true);
    assert_eq!(
        lookup(&state, "A", &[key(), key()], &allowed)["items"][0]["status"],
        "missing"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    {
        let mut cache = state.cache.lock().unwrap();
        cache
            .entries
            .values_mut()
            .for_each(|entry| entry.at = Instant::now() - MISS_TTL);
    }
    let _ = lookup(&state, "A", &[key()], &allowed);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let mut cache = Cache::default();
    for i in 0..MAX_ENTRIES + 3 {
        cache.add(
            CacheKey {
                profile: "synthetic".into(),
                pair: Pair {
                    artist: "synthetic".into(),
                    album: i.to_string(),
                },
            },
            Outcome::Missing,
        );
    }
    assert_eq!(cache.entries.len(), MAX_ENTRIES);
}
#[test]
fn simultaneous_duplicates_fetch_once() {
    let mock = Mock::default();
    let calls = mock.calls.clone();
    let state = Arc::new(OnlineArtwork::with_transport(Box::new(mock)));
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let state = state.clone();
            thread::spawn(move || {
                assert_eq!(
                    lookup(&state, "same", &[key()], &AtomicBool::new(true))["items"][0]["status"],
                    "found"
                );
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}
#[test]
fn cancellation_during_fetch_discards_entire_response_and_cache() {
    struct BlockingMock {
        enter: Arc<Barrier>,
        release: Arc<Barrier>,
    }
    impl Transport for BlockingMock {
        fn fetch(
            &self,
            request: Request<'_>,
            active: &dyn Fn() -> bool,
        ) -> Result<Vec<u8>, Outcome> {
            match request {
                Request::MusicBrainz(_) => {
                    self.enter.wait();
                    self.release.wait();
                    Ok(album())
                }
                _ => {
                    assert!(!active());
                    panic!("must not make another request")
                }
            }
        }
    }
    let enter = Arc::new(Barrier::new(2));
    let release = Arc::new(Barrier::new(2));
    let state = Arc::new(OnlineArtwork::with_transport(Box::new(BlockingMock {
        enter: enter.clone(),
        release: release.clone(),
    })));
    let allowed = Arc::new(AtomicBool::new(true));
    let t = {
        let state = state.clone();
        let allowed = allowed.clone();
        thread::spawn(move || lookup(&state, "synthetic", &[key()], &allowed))
    };
    enter.wait();
    allowed.store(false, Ordering::Release);
    state.clear_profile("synthetic");
    // Even if consent is granted again before the old request completes.
    allowed.store(true, Ordering::Release);
    release.wait();
    assert_eq!(t.join().unwrap()["items"][0]["status"], "disabled");
    assert!(state.cache.lock().unwrap().entries.is_empty());
}
#[test]
fn global_musicbrainz_spacing_without_network() {
    let yes = || true;
    let circuit = ProviderCircuit::default();
    circuit.before_request(Provider::MusicBrainz, &yes).unwrap();
    let start = Instant::now();
    circuit.before_request(Provider::MusicBrainz, &yes).unwrap();
    assert!(start.elapsed() >= Duration::from_secs(1));
    assert_eq!(
        circuit.before_request(Provider::MusicBrainz, &|| false),
        Err(Outcome::Disabled)
    );
}

/// A fully synthetic provider; simulate the real header-based circuit
/// transitions without opening network connections or sending music metadata.
struct CircuitMock {
    circuit: Arc<ProviderCircuit>,
    calls: Arc<AtomicUsize>,
    mode: Arc<AtomicUsize>,
}
impl Transport for CircuitMock {
    fn fetch(&self, request: Request<'_>, active: &dyn Fn() -> bool) -> Result<Vec<u8>, Outcome> {
        if !active() {
            return Err(Outcome::Disabled);
        }
        if self.circuit.paused() {
            return Err(Outcome::Deferred);
        }
        self.calls.fetch_add(1, Ordering::SeqCst);
        match request {
            Request::MusicBrainz(p) => {
                match self.mode.load(Ordering::SeqCst) {
                    1 => {
                        let mut h = header::HeaderMap::new();
                        h.insert(header::RETRY_AFTER, header::HeaderValue::from_static("1"));
                        h.insert(
                            "x-ratelimit-zone",
                            header::HeaderValue::from_static("global"),
                        );
                        h.insert(
                            "x-ratelimit-who",
                            header::HeaderValue::from_static("do-not-expose"),
                        );
                        assert!(self.circuit.http_failure(Provider::MusicBrainz, 503, &h));
                        return Err(Outcome::Error);
                    }
                    2 => {
                        let mut h = header::HeaderMap::new();
                        h.insert(header::RETRY_AFTER, header::HeaderValue::from_static("120"));
                        h.insert("x-ratelimit-zone", header::HeaderValue::from_static("ip"));
                        assert!(self.circuit.http_failure(Provider::MusicBrainz, 429, &h));
                        return Err(Outcome::Error);
                    }
                    3 => {
                        self.circuit.transport_failure(Provider::MusicBrainz, true);
                        return Err(Outcome::Error);
                    }
                    4 => {
                        self.circuit.transport_failure(Provider::MusicBrainz, false);
                        return Err(Outcome::Error);
                    }
                    _ => {}
                }
                Ok(search(vec![row(GROUP, &p.artist, &p.album)], 1))
            }
            Request::GroupArt(id) => {
                assert_eq!(id, GROUP);
                if self.mode.load(Ordering::SeqCst) == 5 {
                    assert!(self.circuit.http_failure(
                        Provider::CoverArt,
                        503,
                        &header::HeaderMap::new()
                    ));
                    return Err(Outcome::Error);
                }
                Ok(cover())
            }
            Request::Thumbnail(r) => {
                assert_eq!(r.release, RELEASE);
                assert_eq!(r.image, ART_ID);
                Ok(sample_png())
            }
            Request::ReleaseGroupProof(_) => panic!("proof stays inside HTTP transport"),
        }
    }
}
fn circuit_state(
    mode: usize,
) -> (
    OnlineArtwork,
    Arc<ProviderCircuit>,
    Arc<AtomicUsize>,
    Arc<AtomicUsize>,
) {
    let circuit = Arc::new(ProviderCircuit::default());
    let calls = Arc::new(AtomicUsize::new(0));
    let mode = Arc::new(AtomicUsize::new(mode));
    let mock = CircuitMock {
        circuit: circuit.clone(),
        calls: calls.clone(),
        mode: mode.clone(),
    };
    (
        OnlineArtwork::with_circuit(Box::new(mock), circuit.clone()),
        circuit,
        calls,
        mode,
    )
}
fn distinct_key(i: usize) -> ArtworkKey {
    let mut k = key();
    k.album = Some(format!("Imaginary Album {i}"));
    k
}
fn expire(circuit: &ProviderCircuit) {
    let mut state = circuit.state.lock().unwrap();
    for pause in state.pauses.iter_mut().flatten() {
        pause.until = Some(Instant::now() - Duration::from_millis(1));
        pause.retry_at = chrono::Utc::now().timestamp_millis() - 1;
    }
}
#[test]
fn global_503_one_attempt_then_deferred_and_sticky_resume() {
    let (state, circuit, calls, mode) = circuit_state(1);
    let allowed = AtomicBool::new(true);
    let keys: Vec<_> = (0..9).map(distinct_key).collect();
    let now = chrono::Utc::now().timestamp_millis();
    let value = lookup(&state, "A", &keys, &allowed);
    let items = value["items"].as_array().unwrap();
    assert_eq!(items[0]["status"], "error");
    assert!(items[1..].iter().all(|item| item["status"] == "deferred"));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(value["pause"]["provider"], "musicbrainz");
    assert_eq!(value["pause"]["kind"], "rate_limited");
    assert_eq!(value["pause"]["httpStatus"], 503);
    assert_eq!(value["pause"]["zone"], "global");
    assert!(value["pause"]["retryAt"].as_i64().unwrap() >= now + MIN_PAUSE_SECONDS as i64 * 1000);
    assert!(!value["pause"].to_string().contains("do-not-expose"));
    assert_eq!(state.current_pause().unwrap(), value["pause"]);
    assert!(state.cache.lock().unwrap().entries.is_empty());
    assert_eq!(
        lookup(&state, "B", &keys, &allowed)["items"][0]["status"],
        "deferred"
    );
    assert_eq!(state.resume().unwrap(), value["pause"]);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    expire(&circuit);
    assert!(
        state.current_pause().is_some(),
        "deadline passing is not consent to retry"
    );
    assert_eq!(
        lookup(&state, "A", &keys, &allowed)["items"][0]["status"],
        "deferred"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(state.resume().is_none());
    mode.store(0, Ordering::SeqCst);
    let value = lookup(&state, "A", &[keys[0].clone()], &allowed);
    assert_eq!(value["items"][0]["status"], "found");
    assert!(value["pause"].is_null());
    assert_eq!(calls.load(Ordering::SeqCst), 4);
}
#[test]
fn cached_success_preserved_while_global_pause_is_shared() {
    let (state, _circuit, calls, mode) = circuit_state(0);
    let allowed = AtomicBool::new(true);
    let first = key();
    let second = distinct_key(1);
    let cached = lookup(&state, "A", &[first.clone()], &allowed)["items"][0].clone();
    assert_eq!(cached["status"], "found");
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    mode.store(1, Ordering::SeqCst);
    let failure = lookup(&state, "A", &[second.clone()], &allowed);
    assert_eq!(failure["items"][0]["status"], "error");
    assert_eq!(calls.load(Ordering::SeqCst), 4);
    let result = lookup(&state, "A", &[first.clone(), second.clone()], &allowed);
    assert_eq!(result["items"][0], cached);
    assert_eq!(result["items"][1]["status"], "deferred");
    assert_eq!(
        lookup(&state, "B", &[first.clone()], &allowed)["items"][0]["status"],
        "deferred"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 4);
    // Consent withdrawal destroys this profile's cached image, not the
    // provider outage state shared by other profiles.
    allowed.store(false, Ordering::Release);
    state.clear_profile("A");
    let disabled = lookup(&state, "A", &[first.clone()], &allowed);
    assert_eq!(disabled["items"][0]["status"], "disabled");
    assert!(disabled["pause"].is_null());
    assert!(state.current_pause().is_some());
    allowed.store(true, Ordering::Release);
    assert_eq!(
        lookup(&state, "A", &[first], &allowed)["items"][0]["status"],
        "deferred"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 4);
}
#[test]
fn http_429_and_transport_timeout_connection_pauses() {
    let allowed = AtomicBool::new(true);
    for (mode, kind, status, provider, zone, attempts, min_seconds) in [
        (2, "rate_limited", Some(429), "musicbrainz", "ip", 1, 120),
        (3, "timeout", None, "musicbrainz", "unknown", 1, 60),
        (4, "connection", None, "musicbrainz", "unknown", 1, 60),
        (5, "unavailable", Some(503), "coverart", "unknown", 2, 60),
    ] {
        let (state, _circuit, calls, _mode) = circuit_state(mode);
        let now = chrono::Utc::now().timestamp_millis();
        let result = lookup(&state, "Synthetic", &[key(), distinct_key(3)], &allowed);
        assert_eq!(result["items"][0]["status"], "error");
        assert_eq!(result["items"][1]["status"], "deferred");
        assert_eq!(result["pause"]["kind"], kind);
        assert_eq!(result["pause"]["httpStatus"], json!(status));
        assert_eq!(result["pause"]["provider"], provider);
        assert_eq!(result["pause"]["zone"], zone);
        assert!(result["pause"]["retryAt"].as_i64().unwrap() >= now + min_seconds * 1000);
        assert_eq!(calls.load(Ordering::SeqCst), attempts);
        assert!(state.resume().is_some());
        assert!(state.cache.lock().unwrap().entries.is_empty());
    }
}
#[test]
fn retry_after_not_truncated_and_sanitized_zones() {
    let circuit = ProviderCircuit::default();
    let mut headers = header::HeaderMap::new();
    headers.insert(
        header::RETRY_AFTER,
        header::HeaderValue::from_static("172800"),
    );
    headers.insert(
        "x-ratelimit-zone",
        header::HeaderValue::from_static("user-agent"),
    );
    assert_eq!(retry_seconds(&headers), 172800);
    let t = (chrono::Utc::now() + chrono::Duration::seconds(190)).to_rfc2822();
    headers.insert(
        header::RETRY_AFTER,
        header::HeaderValue::from_str(&t).unwrap(),
    );
    assert!(retry_seconds(&headers) >= 189);
    assert!(!circuit.http_failure(Provider::MusicBrainz, 404, &headers));
    assert!(circuit.current_pause().is_none());
    assert!(circuit.http_failure(Provider::MusicBrainz, 501, &headers));
    assert_eq!(circuit.current_pause().unwrap()["kind"], "http");
    assert_eq!(circuit.current_pause().unwrap()["zone"], "user_agent");
    assert_eq!(circuit.current_pause().unwrap()["httpStatus"], 501);
    let old = circuit.current_pause().unwrap()["retryAt"]
        .as_i64()
        .unwrap();
    // A later shorter limit cannot shorten an active provider cooldown.
    headers.insert(header::RETRY_AFTER, header::HeaderValue::from_static("1"));
    assert!(circuit.http_failure(Provider::MusicBrainz, 429, &headers));
    assert!(
        circuit.current_pause().unwrap()["retryAt"]
            .as_i64()
            .unwrap()
            >= old
    );
}
#[test]
fn concurrent_profiles_share_one_actual_provider_failure() {
    let (state, _circuit, calls, _mode) = circuit_state(1);
    let state = Arc::new(state);
    let barrier = Arc::new(Barrier::new(5));
    let threads: Vec<_> = (0..4)
        .map(|i| {
            let state = state.clone();
            let barrier = barrier.clone();
            thread::spawn(move || {
                barrier.wait();
                lookup(
                    &state,
                    &format!("synthetic-{i}"),
                    &[distinct_key(i)],
                    &AtomicBool::new(true),
                )["items"][0]["status"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
        })
        .collect();
    barrier.wait();
    let statuses: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    assert_eq!(statuses.iter().filter(|v| v.as_str() == "error").count(), 1);
    assert_eq!(
        statuses.iter().filter(|v| v.as_str() == "deferred").count(),
        3
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
#[test]
fn timed_out_response_body_opens_provider_pause() {
    struct TimedOutRead;
    impl Read for TimedOutRead {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "synthetic",
            ))
        }
    }
    let circuit = ProviderCircuit::default();
    let result = read_bounded_with_io(TimedOutRead, 1024, &|| true, &|err| {
        circuit.transport_failure(Provider::CoverArt, io_timed_out(err))
    });
    assert_eq!(result, Err(Outcome::Error));
    let pause = circuit.current_pause().unwrap();
    assert_eq!(pause["provider"], "coverart");
    assert_eq!(pause["kind"], "timeout");
    assert!(pause["httpStatus"].is_null());
}

#[test]
fn restored_pause_is_sticky_and_rejects_untrusted_fields() {
    let (state, _circuit, calls, _mode) = circuit_state(0);
    let allowed = AtomicBool::new(true);
    let prior = json!({"provider":"musicbrainz","kind":"rate_limited","httpStatus":503,"zone":"global",
        "retryAt":chrono::Utc::now().timestamp_millis()-1000});
    state.restore_pause(&prior).unwrap();
    assert_eq!(state.current_pause().unwrap(), prior);
    assert_eq!(
        lookup(&state, "Synthetic", &[key()], &allowed)["items"][0]["status"],
        "deferred"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    for bad in [
        json!(null),
        json!({"provider":"musicbrainz","kind":"rate_limited","httpStatus":503,"zone":"global","retryAt":1,"url":"https://synthetic.invalid"}),
        json!({"provider":"unknown","kind":"rate_limited","httpStatus":503,"zone":"global","retryAt":1}),
        json!({"provider":"musicbrainz","kind":"connection","httpStatus":503,"zone":"unknown","retryAt":1}),
        json!({"provider":"musicbrainz","kind":"rate_limited","httpStatus":503,"zone":"synthetic@email.invalid","retryAt":1}),
        json!({"provider":"musicbrainz","kind":"rate_limited","httpStatus":503,"zone":"global","retryAt":-1}),
        json!({"provider":"musicbrainz","kind":"rate_limited","httpStatus":503,"zone":"global","retryAt":2.5}),
        json!({"provider":"musicbrainz","kind":"rate_limited","httpStatus":503,"zone":"global","retryAt":8_640_000_000_000_001_i64}),
        json!({"provider":"musicbrainz","kind":"rate_limited","zone":"global","retryAt":1}),
    ] {
        assert!(state.restore_pause(&bad).is_err());
        assert_eq!(state.current_pause().unwrap(), prior);
    }
    assert!(state.resume().is_none());
    assert_eq!(
        lookup(&state, "Synthetic", &[key()], &allowed)["items"][0]["status"],
        "found"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}
#[test]
fn future_restore_cannot_be_resumed_or_shortened_early() {
    let (state, _circuit, calls, _mode) = circuit_state(0);
    let allowed = AtomicBool::new(true);
    let now = chrono::Utc::now().timestamp_millis();
    let later = json!({"provider":"coverart","kind":"unavailable","httpStatus":503,"zone":"unknown","retryAt":now+300_000});
    state.restore_pause(&later).unwrap();
    let earlier = json!({"provider":"coverart","kind":"connection","httpStatus":null,"zone":"unknown","retryAt":now+60_000});
    state.restore_pause(&earlier).unwrap();
    assert_eq!(state.current_pause().unwrap(), later);
    assert_eq!(state.resume().unwrap(), later);
    assert_eq!(
        lookup(&state, "Synthetic", &[key()], &allowed)["items"][0]["status"],
        "deferred"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn state_error_marker_and_cache_only_read_are_safe() {
    let (state, _circuit, calls, _mode) = circuit_state(0);
    let allowed = AtomicBool::new(true);
    let result = state
        .lookup_cached("Synthetic", &[key(), distinct_key(2)], &allowed)
        .unwrap();
    assert_eq!(result["items"][0]["status"], "deferred");
    assert_eq!(result["items"][1]["status"], "deferred");
    assert!(result["pause"].is_null());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let found = lookup(&state, "Synthetic", &[key()], &allowed)["items"][0].clone();
    assert_eq!(found["status"], "found");
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    let marker = json!({"provider":"musicbrainz","kind":"state_error","httpStatus":null,"zone":"unknown",
        "retryAt":chrono::Utc::now().timestamp_millis()-1});
    state.restore_pause(&marker).unwrap();
    let bad = json!({"provider":"musicbrainz","kind":"state_error","httpStatus":503,"zone":"unknown","retryAt":1});
    assert!(state.restore_pause(&bad).is_err());
    let paused = state
        .lookup_cached("Synthetic", &[key(), distinct_key(2)], &allowed)
        .unwrap();
    assert_eq!(paused["items"][0], found);
    assert_eq!(paused["items"][1]["status"], "deferred");
    assert_eq!(paused["pause"], marker);
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    state.clear_profile("Synthetic");
    let cleared = state
        .lookup_cached("Synthetic", &[key()], &allowed)
        .unwrap();
    assert_eq!(cleared["items"][0]["status"], "deferred");
    allowed.store(false, Ordering::SeqCst);
    let disabled = state
        .lookup_cached("Synthetic", &[key()], &allowed)
        .unwrap();
    assert_eq!(disabled["items"][0]["status"], "disabled");
    assert!(disabled["pause"].is_null());
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}
#[test]
fn cache_only_does_not_wait_for_fetch_gate() {
    let (state, _circuit, calls, _mode) = circuit_state(0);
    let _busy = state.gate.lock().unwrap();
    let result = state
        .lookup_cached("Synthetic", &[key()], &AtomicBool::new(true))
        .unwrap();
    assert_eq!(result["items"][0]["status"], "deferred");
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
