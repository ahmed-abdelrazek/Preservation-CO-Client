use super::*;

#[test]
fn window_events_only_fire_on_transitions() {
    let cues = |from: Windows, to| from.cues(to).collect::<Vec<_>>();
    let empty = Windows::default();
    let visible = Windows {
        panel: Some(crate::world_ui::Panel::Team),
        ..empty
    };
    assert_eq!(cues(empty, visible), [Ui::Open]);
    assert_eq!(cues(visible, visible), []);
    assert_eq!(cues(visible, empty), [Ui::Close]);
    let nested = Windows {
        overlays: 1,
        ..visible
    };
    assert_eq!(cues(visible, nested), [Ui::Open]);
    assert_eq!(cues(nested, nested), []);
    assert_eq!(cues(nested, visible), [Ui::Close]);
    let offer = nested.with_training(Some(Training::Offer));
    let report = nested.with_training(Some(Training::Report));
    assert_eq!(cues(nested, offer), [Ui::OfferOpen]);
    assert_eq!(cues(offer, offer), []);
    assert_eq!(cues(offer, nested), [Ui::WindowClose]);
    assert_eq!(cues(nested, report), [Ui::Open]);
    assert_eq!(cues(offer, report), [Ui::WindowClose, Ui::Open]);
    let c = ActionSoundCatalog::parse_action_sound(b"3.999.110=sound/walk.wav\n");
    assert_eq!(
        action_sound(&c, 3, 410, Action::WalkRight),
        Some("sound/walk.wav")
    );
}

#[test]
fn swing_sounds_use_each_action_key_even_when_motion_paths_alias() {
    let catalog = ActionSoundCatalog::parse_action_sound(
        b"3.000.401=sound/one.wav\n3.000.402=sound/two.wav\n3.000.403=sound/three.wav\n",
    );
    assert_eq!(
        action_sound(&catalog, 3, 0, Action::AttackSecond),
        Some("sound/two.wav")
    );
    assert_eq!(
        action_sound(&catalog, 3, 0, Action::Spin),
        Some("sound/three.wav")
    );
    assert_eq!(action_sound(&catalog, 3, 0, Action::AttackFourth), None);
}

#[test]
fn equipped_sound_precedes_generic_and_absence_stays_silent() {
    let catalog = ActionSoundCatalog::parse_action_sound(
            b"3.611.130=sound/equipped.wav\n3.999.130=sound/jump.wav\n3.999.120=sound/runL.wav\n3.999.121=sound/runR.wav\n"
        );
    assert_eq!(
        action_sound(&catalog, 3, 611, Action::Jump),
        Some("sound/equipped.wav")
    );
    assert_eq!(
        action_sound(&catalog, 3, 410, Action::Jump),
        Some("sound/jump.wav")
    );
    assert_eq!(
        action_sound(&catalog, 3, 611, Action::RunLeft),
        Some("sound/runl.wav")
    );
    assert_eq!(
        action_sound(&catalog, 3, 611, Action::RunRight),
        Some("sound/runr.wav")
    );
    assert_eq!(action_sound(&catalog, 3, 611, Action::Idle), None);
    assert!(decode_audio_bytes(vec![0; 16]).is_err());
}

#[test]
fn rapid_fire_uses_the_bow_swing_instead_of_per_arrow_impact_audio() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/ActionSound.ini").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let catalog = ActionSoundCatalog::parse(
        &assets.read("ini/sound.ini").unwrap_or_default(),
        &assets.read("ini/ActionSound.ini").unwrap(),
    );
    for body in 1..=4 {
        assert_eq!(
            action_sound(&catalog, body, 500, Action::Attack),
            Some("sound/bow01.wav")
        );
        assert_eq!(action_sound(&catalog, body, 500, Action::RapidFire), None);
    }
    decode_audio_bytes(assets.read("sound/bow01.wav").unwrap()).unwrap();
    let mut scene = crate::actors::Scene::default();
    scene.magic = Some(
        sandbox_data::magic::Catalog::parse(&assets.read("ini/MagicType.dat").unwrap())
            .unwrap()
            .into(),
    );
    for level in 0..=5 {
        let spell = sandbox_net::combat::SpellEffect {
            actor: 1,
            source_position: Some([10, 10]),
            position: [14, 10],
            skill: 8000,
            level,
            targets: vec![(2, 7, 0)],
            raw: vec![],
        };
        assert!(scene.bow_swing(&spell));
        assert!(scene.spell_sounds(&spell).is_empty());
        assert!(scene.sound_cues(8000, level).is_empty());
    }
}

#[test]
fn media_effect_maps_hp_mp_and_arrow_sounds_and_decodes_cleanly() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/MediaEffect.ini").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).expect("5065 assets");
    let map =
        parse_media_effect_sounds(&assets.read("ini/MediaEffect.ini").expect("MediaEffect.ini"));
    for (path, count) in [
        ("sound/gethp.wav", 9),
        ("sound/getmp.wav", 7),
        ("sound/getarrow.wav", 18),
    ] {
        assert_eq!(map.values().filter(|s| s.as_str() == path).count(), count);
    }
    assert_eq!(map.len(), 34);
    assert_eq!(
        map.get(&1_000_000).map(String::as_str),
        Some("sound/gethp.wav")
    );
    assert_eq!(
        map.get(&1_001_000).map(String::as_str),
        Some("sound/getmp.wav")
    );
    assert_eq!(
        map.get(&1_050_000).map(String::as_str),
        Some("sound/getarrow.wav")
    );
    for path in [
        "sound/gethp.wav",
        "sound/getmp.wav",
        "sound/getarrow.wav",
        Ui::Open.path(),
        Ui::Close.path(),
        Ui::Click.path(),
        "sound/jump.wav",
        "sound/walk.wav",
        "sound/runl.wav",
        "sound/runr.wav",
    ] {
        let mut clip = decode_audio_bytes(assets.read(path).expect("sound bytes"))
            .expect("valid original sound clip");
        assert!(clip.total_duration().is_some());
        assert!(clip.any(|sample| sample.abs() > 0.0), "{path}");
    }
}

#[test]
fn slider_curves_follow_the_native_steps() {
    assert_eq!(effects_gain(1.), 1.);
    // Forty steps of 0.5 dB.
    assert!((effects_gain(0.6) - 0.1).abs() < 1e-6);
    assert!(effects_gain(0.2) > 0.);
    assert_eq!(effects_gain(0.19), 0.);
    assert_eq!(music_gain(1.), 1.);
    assert!((music_gain(1. / 3.) - 0.1).abs() < 1e-3);
    assert!(music_gain(0.01) > 0.);
    assert_eq!(music_gain(0.), 0.);
}

#[test]
fn music_and_effects_are_silenced_independently() {
    assert_eq!(levels(1., 1., true), (1., 1.));
    assert_eq!(levels(0., 1., true), (0., 1.));
    assert_eq!(levels(1., 0., true), (1., 0.));
    // Out of focus, only the effects stop.
    assert_eq!(levels(1., 1., false), (1., 0.));
}

#[test]
fn only_a_dead_stream_is_reopened() {
    use rodio::CpalErrorKind as Kind;
    assert!(fatal(Kind::DeviceNotAvailable));
    assert!(fatal(Kind::StreamInvalidated));
    for kind in [
        Kind::DeviceBusy,
        Kind::DeviceChanged,
        Kind::HostUnavailable,
        Kind::RealtimeDenied,
    ] {
        assert!(!fatal(kind), "{kind:?}");
    }
}

/// Loaded audio playing into a mixer that nothing listens to.
pub(super) fn silent_output() -> Option<(MovementAudio, rodio::mixer::MixerSource)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/MediaEffect.ini").is_file() {
        return None;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let character = crate::character::Character::load(&mut assets, 3).unwrap();
    let mut audio = MovementAudio::load(&mut assets, &character).unwrap();
    let (mixer, source) = rodio::mixer::mixer(
        std::num::NonZero::new(1).unwrap(),
        std::num::NonZero::new(8000).unwrap(),
    );
    audio.output = Some(mixer);
    Some((audio, source))
}

#[test]
fn one_shots_restart_by_path_even_at_capacity_and_allow_independent_kills() {
    let channels = std::num::NonZero::new(1).unwrap();
    let rate = std::num::NonZero::new(8000).unwrap();
    let (mixer, mut stream) = rodio::mixer::mixer(channels, rate);
    let clip = SamplesBuffer::new(channels, rate, vec![0.25; 800]);
    let mut voices = OneShots::<3>::default();
    assert!(voices.play(&mixer, Repeat::Restart, "sound/hit.wav", &clip, 0.5, 1.));
    for _ in 0..32 {
        assert!(voices.play(&mixer, Repeat::Restart, "Sound\\HIT.wav", &clip, 1., 1.));
    }
    // Rodio can pad the start of a newly connected player with silence.
    assert_eq!(stream.by_ref().take(256).find(|s| *s != 0.), Some(0.25));
    assert_eq!(voices.active.len(), 1);
    assert!(voices.play(&mixer, Repeat::Overlap, "sound/hit.wav", &clip, 0.5, 1.));
    assert!(voices.play(&mixer, Repeat::Restart, "sound/other.wav", &clip, 0.5, 1.));
    assert!(!voices.play(&mixer, Repeat::Overlap, "sound/hit.wav", &clip, 1., 1.));
    assert!(voices.play(&mixer, Repeat::Restart, "sound/hit.wav", &clip, 0.5, 1.));
    assert!(stream.by_ref().take(256).any(|s| s == 0.375));
    assert!(!voices.play(&mixer, Repeat::Overlap, "sound/hit.wav", &clip, 1., 1.));
    for _ in 0..1600 {
        stream.next();
    }
    assert!(voices.play(&mixer, Repeat::Restart, "sound/hit.wav", &clip, 1., 1.));
    assert_eq!(voices.active.len(), 1);
    voices.clear();
    assert!(voices.active.is_empty());
}

#[test]
fn delayed_hits_restart_across_targets_and_frames_but_killing_impacts_overlap() {
    let Some((mut audio, _stream)) = silent_output() else {
        return;
    };
    let mut scene = crate::actors::Scene::default();
    let path = Ui::Click.path();
    scene.siege_tiles.insert(8, [11, 10]);
    scene.siege_tiles.insert(9, [12, 10]);
    for _ in 0..3 {
        for target in [8, 9] {
            audio.queue_impact(Instant::now(), 0., Repeat::Restart, target, path);
        }
    }
    audio.play_spell_cues(&scene, 1, [10., 10.]);
    assert_eq!(audio.pending_sounds.len(), 6);
    scene
        .effect_sounds
        .insert(path.into(), audio.interface[path].clone());
    audio.play_spell_cues(&scene, 1, [10., 10.]);
    assert!(audio.pending_sounds.is_empty());
    assert_eq!(audio.voices.active.len(), 1);
    audio.cue(Ui::Click);
    audio.queue_impact(Instant::now(), 0., Repeat::Restart, 9, path);
    audio.play_spell_cues(&scene, 1, [10., 10.]);
    assert_eq!(audio.voices.active.len(), 1);
    for target in [8, 9] {
        audio.queue_impact(Instant::now(), 0., Repeat::Overlap, target, path);
    }
    audio.play_spell_cues(&scene, 1, [10., 10.]);
    assert_eq!(audio.voices.active.len(), 3);
    audio.reset_combat();
    assert!(audio.voices.active.is_empty());
}

fn volumes(audio: &MovementAudio) -> Vec<f32> {
    audio
        .voices
        .active
        .iter()
        .map(|voice| voice.player.volume())
        .chain(audio.world.volumes())
        .collect()
}

#[test]
fn the_effects_volume_reaches_every_effect_voice() {
    let Some((mut audio, _source)) = silent_output() else {
        return;
    };
    let rain = sandbox_net::packet::Weather {
        weather_type: 2,
        intensity: 500,
        direction: 0,
        appearance: 0,
    };
    let play = |audio: &mut MovementAudio, sequence| {
        audio.play_action(Action::Jump);
        audio.cue(Ui::Click);
        audio.play_item_use(1_000_000);
        audio.service_cues(&[(
            sequence,
            std::time::Instant::now(),
            sandbox_net::state::ServiceCue::Enchanted,
        )]);
        audio.world_tick(Some(rain), 1);
    };
    play(&mut audio, 1);
    let clip = &audio.interface[Ui::Click.path()];
    audio.voices.play(
        audio.output.as_ref().unwrap(),
        Repeat::Restart,
        "spell.wav",
        clip,
        0.8,
        audio.volume,
    );
    let full = volumes(&audio);
    // Jump, click, item, spell, enchant, firework and the rain loop.
    assert_eq!(full.len(), 7);
    assert!(full.iter().all(|v| *v > 0.), "{full:?}");

    audio.set_volume(0.);
    audio.world_tick(Some(rain), 0);
    assert!(volumes(&audio).iter().all(|v| *v == 0.));
    // Sounds that start while muted stay muted.
    play(&mut audio, 2);
    assert!(volumes(&audio).iter().all(|v| *v == 0.));

    audio.set_volume(1.);
    audio.world_tick(Some(rain), 0);
    assert!(volumes(&audio).iter().all(|v| *v > 0.));
}

#[test]
fn a_lost_device_is_dropped_once_and_then_retried_quietly() {
    let Some((mut audio, _source)) = silent_output() else {
        return;
    };
    audio.cue(Ui::Click);
    audio.world_tick(None, 1);
    let now = std::time::Instant::now();
    assert!(!audio.recover(now), "nothing was lost");
    assert!(!volumes(&audio).is_empty());

    audio.lost.store(true, Ordering::Relaxed);
    assert!(audio.recover(now));
    assert!(volumes(&audio).is_empty());
    // Whether or not a device opened, the same loss is not handled twice.
    assert!(!audio.recover(now));
}
