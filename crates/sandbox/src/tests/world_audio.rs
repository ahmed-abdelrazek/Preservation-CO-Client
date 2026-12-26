use super::*;

#[test]
fn late_music_cannot_restart_after_transfer_or_logout() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/MusicRegion.ini").is_file() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut audio = WorldAudio::load(&mut assets).unwrap();
    let region = &audio.regions[0];
    let map = region.map;
    let position = [region.bounds[0], region.bounds[1]];
    let channels = std::num::NonZero::new(1).unwrap();
    let rate = std::num::NonZero::new(8000).unwrap();
    let (mixer, mut stream) = rodio::mixer::mixer(channels, rate);
    let clip = SamplesBuffer::new(channels, rate, vec![0.25; 8000]);
    let (requests, jobs) = mpsc::sync_channel(1);
    let (done, replies) = mpsc::sync_channel(1);
    audio.worker = Some((requests, replies));
    audio.update(map, position, Some(&mixer), 1., true);
    let (old, _) = jobs.try_recv().unwrap();
    audio.update(u32::MAX, position, Some(&mixer), 1., true);
    done.send((old, Ok(clip.clone()))).unwrap();
    audio.update(map, position, Some(&mixer), 1., true);
    assert!(audio.voice.is_none());
    let (current, _) = jobs.try_recv().unwrap();
    assert_ne!(old, current);
    done.send((current, Ok(clip))).unwrap();
    audio.update(map, position, Some(&mixer), 1., true);
    assert_eq!(stream.by_ref().take(256).find(|s| *s != 0.), Some(0.25));
    audio.update(map, position, Some(&mixer), 0., true);
    assert_eq!(audio.voice.as_ref().unwrap().volume(), 0.);
    audio.update(map, position, Some(&mixer), 1., false);
    assert!(audio.voice.is_none() && audio.region.is_none());
    assert!(stream.skip(1024).take(256).all(|s| s == 0.));
}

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
