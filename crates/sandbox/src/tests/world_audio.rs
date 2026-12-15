use super::*;
#[test]
fn music_catalog_rejects_traversal_and_excessive_lists() {
    let fixture = |path: &str, count: u32| {
        format!(
            "[MusicRegion001]\nMapid=1002\nBound_X=1\nBound_Y=2\nBound_CX=10\nBound_CY=10\nTitleMusic={path}\nTitleMusicTime=30\nAmount={count}\nDelayTime=5\n"
        )
    };
    assert!(regions(fixture("sound/music03.mp3", 0).as_bytes()).is_ok());
    assert!(regions(fixture("sound/../secret.mp3", 0).as_bytes()).is_err());
    assert!(regions(fixture("sound/music03.mp3", 33).as_bytes()).is_err());
}
#[test]
fn region_bounds_are_map_specific_and_do_not_overflow() {
    let r = vec![Region {
        id: 1,
        map: 1002,
        bounds: [345, 210, 185, 243],
        title: None,
        tracks: vec![],
        delay: 5,
    }];
    assert_eq!(selected(&r, 1002, [400, 300]), Some(0));
    assert_eq!(selected(&r, 1002, [530, 300]), None);
    assert_eq!(selected(&r, 1000, [400, 300]), None);
    assert_eq!(selected(&r, 1002, [u32::MAX, 0]), None);
}

#[test]
fn ambient_and_remote_audio_attenuation_bound_distance_and_volume() {
    assert!((ambient_gain([100.0, 100.0], [100.0, 100.0], 500, 80, 1.0) - 0.8).abs() < 1e-4);
    assert!((ambient_gain([350.0, 100.0], [100.0, 100.0], 500, 100, 0.5) - 0.25).abs() < 1e-4);
    assert_eq!(
        ambient_gain([600.0, 100.0], [100.0, 100.0], 500, 100, 1.0),
        0.0
    );
    assert_eq!(
        ambient_gain([100.0, 100.0], [100.0, 100.0], 0, 100, 1.0),
        0.0
    );

    assert!(
        (crate::audio::MovementAudio::remote_gain([10.0, 10.0], [10.0, 10.0], 1.0) - 0.8).abs()
            < 1e-4
    );
    assert_eq!(
        crate::audio::MovementAudio::remote_gain([10.0, 10.0], [29.0, 10.0], 1.0),
        0.0
    );
}
