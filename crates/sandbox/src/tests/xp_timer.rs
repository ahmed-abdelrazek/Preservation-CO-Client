use super::*;
#[test]
fn the_active_indicator_follows_the_native_window_and_blocks() {
    let ms = Duration::from_millis;
    let active = 0x80_0000;
    // Not active, dead, or the ready prompt is showing: nothing.
    assert_eq!(fire_remaining(0, 0, ms(0), ms(0)), None);
    assert_eq!(fire_remaining(active | 0x20, 0, ms(0), ms(0)), None);
    assert_eq!(fire_remaining(active | 0x10, 0, ms(0), ms(0)), None);
    assert_eq!(fire_remaining(0x10, 0, ms(0), ms(0)), None);
    // Fresh activation: the full window; either status bit counts.
    assert_eq!(fire_remaining(active, 0, ms(0), ms(0)), Some(20_000));
    assert_eq!(fire_remaining(0x4_0000, 0, ms(0), ms(0)), Some(20_000));
    // It drains from the anchor, and a kill extension (a later anchor) refills it.
    assert_eq!(fire_remaining(active, 0, ms(7000), ms(7000)), Some(13_000));
    assert_eq!(fire_remaining(active, 0, ms(7000), ms(6000)), Some(14_000));
    // Extra blocks hold it at the full window, even totals with no block art.
    assert_eq!(fire_remaining(active, 3, ms(2999), ms(2999)), Some(20_000));
    assert_eq!(fire_remaining(active, 5, ms(4000), ms(4000)), Some(20_000));
    assert_eq!(fire_remaining(active, 3, ms(3000), ms(3000)), Some(17_000));
    // Past the window it parks at the native 50 ms floor.
    assert_eq!(fire_remaining(active, 0, ms(30_000), ms(30_000)), Some(50));
    assert_eq!(fire_remaining(active, 0, ms(19_980), ms(19_980)), Some(50));
    // Position: x runs from 100 to the right edge at the bar's height.
    assert_eq!(fire_position(20_000, [1024, 768]), Some([100., 673.]));
    assert_eq!(fire_position(10_000, [1024, 768]), Some([562., 673.]));
    assert_eq!(fire_position(50, [1024, 768]), Some([1021.0, 673.]));
    assert_eq!(fire_position(13_000, [1366, 900]), Some([543.0, 805.]));
    // Out-of-range input is clamped like the native check; tiny viewports draw nothing.
    assert_eq!(
        fire_position(0, [1024, 768]),
        fire_position(50, [1024, 768])
    );
    assert_eq!(
        fire_position(99_999, [1024, 768]),
        fire_position(50, [1024, 768])
    );
    assert!(fire_position(10_000, [100, 768]).is_none());
    assert!(fire_position(10_000, [1024, 50]).is_none());
}
#[test]
fn extra_time_blocks_count_down_from_the_right_and_pick_their_colour() {
    let second = Duration::from_secs;
    // Three extra seconds: three red blocks, rightmost first, 35 px apart.
    let (frame, positions) = blocks(3, Duration::ZERO, [1024, 768]).unwrap();
    assert_eq!(frame, 2);
    assert_eq!(positions, vec![[979., 618.], [944., 618.], [909., 618.]]);
    // One block disappears per whole elapsed second; sub-second time does not count.
    assert_eq!(
        blocks(3, Duration::from_millis(999), [1024, 768])
            .unwrap()
            .1
            .len(),
        3
    );
    assert_eq!(blocks(3, second(1), [1024, 768]).unwrap().1.len(), 2);
    assert_eq!(
        blocks(3, second(2), [1024, 768]).unwrap().1,
        vec![[909., 618.]]
    );
    assert!(blocks(3, second(3), [1024, 768]).is_none());
    // The frame is chosen by the extra total, not by what remains.
    assert_eq!(blocks(1, Duration::ZERO, [1024, 768]).unwrap().0, 0);
    assert_eq!(blocks(2, second(1), [1024, 768]).unwrap().0, 1);
    // Totals the original has no art for draw nothing.
    assert!(blocks(0, Duration::ZERO, [1024, 768]).is_none());
    assert!(blocks(4, Duration::ZERO, [1024, 768]).is_none());
    // Wider viewports keep the right anchor; tiny ones draw nothing.
    assert_eq!(
        blocks(1, Duration::ZERO, [1366, 900]).unwrap().1,
        vec![[1251., 750.]]
    );
    assert!(blocks(1, Duration::ZERO, [100, 768]).is_none());
    assert!(blocks(1, Duration::ZERO, [1024, 100]).is_none());
}
#[test]
fn countdown_shrinks_from_left_and_changes_green_yellow_red() {
    assert_eq!(
        bar(Duration::ZERO, [1024, 768]),
        Some(([100., 673., 914., 10.], 0))
    );
    assert_eq!(
        bar(Duration::from_secs(10), [1024, 768]),
        Some(([557., 673., 457., 10.], 255))
    );
    assert!(bar(WINDOW, [1024, 768]).is_none());
    assert_eq!(palette(0), [0, 255, 0, 255]);
    assert_eq!(palette(255), [255, 255, 0, 255]);
    assert_eq!(palette(510), [255, 0, 0, 255]);
    assert_eq!(
        bar(Duration::ZERO, [1366, 900]).unwrap().0,
        [100., 805., 1256., 10.]
    );
}
