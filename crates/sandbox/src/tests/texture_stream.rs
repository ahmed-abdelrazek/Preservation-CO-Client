use super::*;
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
