use super::*;
#[test]
fn waits_for_presentation_then_uses_authored_time_and_holds_the_end() {
    let mut clip = Playback::default();
    assert_eq!(clip.frame(Duration::from_secs(60)), 1);
    clip.presented(Duration::from_secs(60));
    for (elapsed, frame) in [
        (0, 1),
        (33_333_334, 2),
        (400_000_000, 13),
        (866_666_667, 27),
    ] {
        assert_eq!(
            clip.frame(Duration::from_secs(60) + Duration::from_nanos(elapsed)),
            frame
        );
    }
    assert!(!clip.finished(Duration::from_secs(70)));
    clip.presented(Duration::from_secs(70));
    assert!(clip.finished(Duration::from_secs(70)));
    assert_eq!(clip.frame(Duration::from_secs(90)), 27);
}
