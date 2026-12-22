use super::*;

#[test]
fn cold_body_holds_actor_but_pending_equipment_does_not() {
    let mut stream = Stream::with_decoder(|_| None).unwrap();
    let parts = ["armor", "hair", "sword", "hair"];
    for _ in 0..2 {
        assert!(stream.waiting_for_body(parts.into_iter(), true, |p| p == "hair", || false));
    }
    assert_eq!(
        stream.pending,
        HashSet::from(["armor".into(), "sword".into()])
    );
    // The first result is a decode failure. Once recorded as missing it
    // must not block the actor or cause an endless retry.
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let (path, image) = loop {
        if let Some(result) = stream.poll() {
            break result;
        }
        assert!(std::time::Instant::now() < until);
        std::thread::yield_now();
    };
    assert_eq!(path, "armor");
    assert!(image.is_none());
    assert!(!stream.waiting_for_body(
        parts.into_iter(),
        true,
        |p| p == path || p == "hair",
        || false
    ));
    assert_eq!(stream.pending.len(), 1);
    assert!(stream.pending.contains("sword"));
    assert!(!stream.waiting_for_body(std::iter::empty(), false, |_| false, || false));
}

#[test]
fn shared_armor_does_not_make_a_new_players_helmet_ready() {
    let mut stream = Stream::with_decoder(|_| None).unwrap();
    let alpha = ["armor", "hair"];
    let gamma = ["armor", "helmet", "blade"];
    assert!(stream.waiting_for_body(alpha.into_iter(), true, |_| false, || false));
    assert!(stream.waiting_for_body(gamma.into_iter(), true, |_| false, || false));
    let shared_ready = |p: &str| matches!(p, "armor" | "hair");
    assert!(!stream.waiting_for_body(alpha.into_iter(), true, shared_ready, || false));
    assert!(stream.waiting_for_body(gamma.into_iter(), true, shared_ready, || false));
    assert!(!stream.waiting_for_body(gamma.into_iter(), true, |p| p != "blade", || false));

    let mut warm = Stream::with_decoder(|_| None).unwrap();
    assert!(warm.waiting_for_body(gamma.into_iter(), true, shared_ready, || false));
    assert!(warm.pending.contains("helmet"));
    assert!(!warm.pending.contains("armor"));
    assert!(!warm.waiting_for_body(gamma.into_iter(), true, shared_ready, || true));
}

#[test]
fn cold_head_precedes_body_without_promoting_weapons_when_hidden() {
    for head in [Some("hair"), Some("helmet"), None] {
        let mut stream = Stream::with_decoder(|_| None).unwrap();
        let parts = || std::iter::once("body").chain(head).chain(["sword", "glow"]);
        assert!(stream.waiting_for_body(parts(), head.is_some(), |_| false, || false));
        let expected = head.into_iter().chain(["body", "sword", "glow"]);
        for path in expected {
            let (decoded, _) = stream
                .results
                .recv_timeout(std::time::Duration::from_secs(2))
                .unwrap();
            assert_eq!(decoded, path);
        }
        assert!(!stream.waiting_for_body(parts(), head.is_some(), |p| p == "body", || true));
    }
}

#[test]
fn blocked_decoder_cannot_block_ui_requests_and_duplicates_stay_bounded() {
    let (entered, ready) = mpsc::sync_channel(1);
    let (release, gate) = mpsc::sync_channel(1);
    let mut first = true;
    let mut stream = Stream::with_decoder(move |_| {
        if first {
            first = false;
            entered.send(()).unwrap();
            let _ = gate.recv();
        }
        None
    })
    .unwrap();
    stream.request("first");
    ready
        .recv_timeout(std::time::Duration::from_secs(2))
        .unwrap();
    for _ in 0..100 {
        stream.request("first");
    }
    assert_eq!(stream.pending.len(), 1);
    assert!(stream.poll().is_none());
    assert!(!stream.prefetch("first"));
    for n in 1..16 {
        assert!(stream.prefetch(&format!("next-{n}")));
    }
    assert!(!stream.prefetch("excess"));
    assert!(stream.request("visible"));
    for n in 0..200 {
        stream.request(&format!("texture-{n}"));
    }
    assert_eq!(stream.pending.len(), 65);
    assert!(stream.waiting_for_body(["body"].into_iter(), false, |_| false, || false));
    assert!(!stream.pending.contains("body"));
    release.send(()).unwrap();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let value = loop {
        if let Some(value) = stream.poll() {
            break value;
        }
        assert!(std::time::Instant::now() < until);
        std::thread::yield_now();
    };
    assert_eq!(value.0, "first");
    assert!(value.1.is_none());
}
