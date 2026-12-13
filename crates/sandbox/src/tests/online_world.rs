use super::*;
#[test]
fn network_completion_is_not_world_readiness_and_preparation_counts_real_work() {
    let p = Progress::default();
    assert_eq!(p.status().0, 0.45);
    p.stage.store(1, Ordering::Relaxed);
    assert_eq!(p.status().0, 0.55);
    p.total.store(100, Ordering::Relaxed);
    p.stage.store(2, Ordering::Relaxed);
    let empty = p.status().0;
    p.decoded.store(50, Ordering::Relaxed);
    let decoded = p.status().0;
    p.uploaded.store(50, Ordering::Relaxed);
    let uploaded = p.status().0;
    assert!(empty < decoded && decoded < uploaded && uploaded < 1.0);
    p.decoded.store(100, Ordering::Relaxed);
    p.uploaded.store(100, Ordering::Relaxed);
    assert!((p.status().0 - 0.94).abs() < 0.0001);
}
