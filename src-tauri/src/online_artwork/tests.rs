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
    before_request(true, &yes).unwrap();
    let start = Instant::now();
    before_request(true, &yes).unwrap();
    assert!(start.elapsed() >= Duration::from_secs(1));
    assert_eq!(before_request(true, &|| false), Err(Outcome::Disabled));
}
