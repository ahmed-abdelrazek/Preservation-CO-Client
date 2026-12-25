use super::*;

fn play(weather_type: i32, intensity: i32, appearance: u32) -> Option<(&'static str, u32)> {
    looping(weather_type, intensity, 0, appearance)
}

#[test]
fn packet_types_are_translated_before_the_clip_is_chosen() {
    assert_eq!(play(1, 500, 0), None);
    assert_eq!(play(2, 500, 0), Some((RAIN, 140)));
    assert_eq!(play(3, 500, 0), Some((SAND, 120)));
    assert_eq!(play(4, 500, 0), Some((SAND, 20)));
    assert_eq!(play(5, 100, 0), Some((LEAF, 120)));
    assert_eq!(play(5, 100, 7), Some((LEAF, 120)));
    assert_eq!(play(5, 100, 8), None);
    assert_eq!(play(6, 100, 0), None);
    assert_eq!(play(7, 10, 0), Some((LEAF, 20)));
    assert_eq!(play(8, 50, 0), Some((SAND, 50)));
    assert_eq!(play(8, 10, 1), None);
    assert_eq!(play(9, 10, 0), Some((SAND, 30)));
    assert_eq!(play(10, 10, 0), Some((WORM, 30)));
    assert_eq!(play(11, 10, 0), None);
}

#[test]
fn levels_follow_intensity_and_bad_packets_are_silent() {
    assert_eq!(play(2, 1, 0), Some((RAIN, 55)));
    assert_eq!(play(2, 200, 0), Some((RAIN, 117)));
    assert_eq!(play(3, 30, 0), Some((SAND, 60)));
    assert_eq!(play(5, 40, 0), Some((LEAF, 60)));
    assert_eq!(play(2, 0, 0), None);
    assert_eq!(play(2, 1023, 0), None);
    assert_eq!(play(2, -1, 0), None);
    assert_eq!(looping(2, 100, 360, 0), None);
    assert_eq!(play(5, 100, u32::MAX), None);
}
