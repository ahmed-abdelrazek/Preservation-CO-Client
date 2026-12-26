use super::super::decode_audio_bytes;
use super::*;
use std::time::Duration;

fn item(kind: u32) -> sandbox_net::ground::Item {
    let mut raw = [0; 20];
    raw[0] = 20;
    raw[2..4].copy_from_slice(&1101_u16.to_le_bytes());
    raw[4] = 42;
    raw[8..12].copy_from_slice(&kind.to_le_bytes());
    raw[18] = 1;
    sandbox_net::ground::Item::decode(&raw).unwrap()
}

#[test]
fn a_drop_is_heard_once_and_never_when_stale() {
    let mut world = World::default();
    let now = Instant::now();
    let stale = now.checked_sub(Duration::from_secs(5)).unwrap();
    let drops = [(1, stale, item(1_000_000)), (2, now, item(1_088_001))];
    assert_eq!(world.fresh_drops(&drops), [item(1_088_001)]);
    assert!(world.fresh_drops(&drops).is_empty());
}

#[test]
fn item_and_money_drops_overlap_once_per_sequence_even_in_large_batches() {
    let Some((mut audio, _stream)) = super::super::tests::silent_output() else {
        return;
    };
    let now = Instant::now();
    let drops: Vec<_> = [
        1_000_000, 1_000_000, 1_090_000, 1_090_000, 1_091_020, 1_091_020,
    ]
    .into_iter()
    .enumerate()
    .map(|(i, kind)| (i as u64, now, item(kind)))
    .collect();
    for _ in 0..2 {
        audio.drops(&drops, [0., 0.]);
        assert_eq!(audio.voices.active.len(), drops.len());
    }
}

#[test]
fn ko_flash_fires_only_on_native_milestones() {
    let mut world = World::default();
    let mut fires = |count| world.ko_milestone(count);
    assert!(!fires(19));
    assert!(fires(20));
    assert!(!fires(20), "an unchanged count stays quiet");
    assert!(!fires(21));
    assert!(fires(50));
    assert!(!fires(52));
    assert!(fires(100));
    assert!(!fires(199));
    assert!(fires(200));
    assert!(!fires(0), "a finished XP window resets quietly");
    assert!(fires(20));
}

#[test]
fn every_new_clip_decodes_from_the_supplied_assets() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/WeaponEffect.ini").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let world = World::load(&mut assets);
    world.check().unwrap();
    // Every shared cue decodes, except the four this install does not ship.
    for path in drop_sound::ALL
        .into_iter()
        .chain(weather_sound::ALL)
        .chain(super::super::Ui::ALL.map(super::super::Ui::path))
        .chain([KO_FLASH, FIREWORK])
    {
        let decoded = assets.read(path).and_then(decode_audio_bytes).is_ok();
        assert_eq!(
            decoded,
            !super::super::NOT_SHIPPED.contains(&path),
            "{path}"
        );
    }
    let catalog =
        sandbox_data::weapon_effect::Catalog::parse(&assets.read("ini/WeaponEffect.ini").unwrap());
    for record in catalog.records() {
        for path in [&record.hit.sound, &record.blocked.sound]
            .into_iter()
            .flatten()
        {
            decode_audio_bytes(assets.read(path).unwrap()).unwrap();
        }
    }
}

#[test]
fn an_enchant_flashes_once_and_never_when_stale() {
    let mut world = World::default();
    let now = Instant::now();
    let stale = now.checked_sub(Duration::from_secs(5)).unwrap();
    assert!(!world.fresh_cues(&[(1, stale, ServiceCue::Enchanted)]));
    let cues = [
        (2, now, ServiceCue::Enchanted),
        (3, now, ServiceCue::Fireworks),
    ];
    assert!(world.fresh_cues(&cues));
    assert!(!world.fresh_cues(&cues), "a repeated snapshot stays quiet");
}

#[test]
fn native_volume_is_logarithmic_and_capped() {
    assert_eq!(native_gain(100), 1.);
    assert_eq!(native_gain(140), 1.);
    assert!((native_gain(60) - 0.1).abs() < 1e-6);
}

#[test]
fn a_weather_loop_restarts_only_when_its_clip_changes() {
    let mut world = World::default();
    let silence = SamplesBuffer::new(
        std::num::NonZero::new(1).unwrap(),
        std::num::NonZero::new(8000).unwrap(),
        vec![0.; 8],
    );
    world
        .clips
        .extend(weather_sound::ALL.map(|path| (path, silence.clone())));
    let (mixer, _source) = rodio::mixer::mixer(
        std::num::NonZero::new(1).unwrap(),
        std::num::NonZero::new(8000).unwrap(),
    );
    let weather = |weather_type, intensity| {
        Some(Weather {
            weather_type,
            intensity,
            direction: 0,
            appearance: 0,
        })
    };
    let playing = |world: &World| world.weather.as_ref().map(|(path, _, _)| *path);
    world.set_weather(Some(&mixer), weather(2, 500), 1.);
    assert_eq!(playing(&world), Some(weather_sound::RAIN));
    world.set_volume(0.);
    assert_eq!(world.weather.as_ref().unwrap().1.volume(), 0.);
    world.set_volume(0.5);
    assert!((world.weather.as_ref().unwrap().1.volume() - 0.4).abs() < 1e-6);
    world.weather.as_ref().unwrap().1.pause();
    world.set_weather(Some(&mixer), weather(2, 100), 1.);
    assert!(world.weather.as_ref().unwrap().1.is_paused(), "same player");
    world.set_weather(Some(&mixer), weather(3, 500), 1.);
    assert_eq!(playing(&world), Some(weather_sound::SAND));
    assert!(!world.weather.as_ref().unwrap().1.is_paused());
    world.set_weather(Some(&mixer), weather(6, 500), 1.);
    assert_eq!(playing(&world), None, "unknown types stay silent");
    world.set_weather(Some(&mixer), weather(2, 500), 1.);
    world.clear();
    assert_eq!(playing(&world), None);
}
