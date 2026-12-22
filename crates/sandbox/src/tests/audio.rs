use super::*;

#[test]
fn window_events_only_fire_on_transitions() {
    let empty = Windows::default();
    let visible = Windows {
        panel: Some(crate::world_ui::Panel::Team),
        overlays: 0,
    };
    assert_eq!(empty.changes(visible), [false, true]);
    assert_eq!(visible.changes(visible), [false, false]);
    assert_eq!(visible.changes(empty), [true, false]);
    let nested = Windows {
        overlays: 1,
        ..visible
    };
    assert_eq!(visible.changes(nested), [false, true]);
    assert_eq!(nested.changes(nested), [false, false]);
    assert_eq!(nested.changes(visible), [true, false]);
    let training = nested.with_training(true);
    assert_eq!(nested.changes(training), [false, true]);
    assert_eq!(training.changes(training), [false, false]);
    assert_eq!(training.changes(nested), [true, false]);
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
        OPEN,
        CLOSE,
        CLICK,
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
