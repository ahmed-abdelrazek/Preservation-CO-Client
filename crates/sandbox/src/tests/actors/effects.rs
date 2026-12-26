use super::*;
#[test]
fn second_rebirth_uses_spawn_then_updates_without_duplicate_holders() {
    let mut scene = Scene::default();
    let hero = 1_000_001;
    let other = 1_000_002u32;
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&other.to_le_bytes());
    raw[60] = 2;
    let spawn = sandbox_net::actors::Spawn::decode(&raw).unwrap();
    scene
        .records
        .insert(other, Actor::new(spawn, Instant::now()));
    scene.sync_role_status(hero, 0, true);
    let clocks = scene.status_clocks.clone();
    scene.sync_role_status(hero, 0, true);
    assert_eq!(scene.status_clocks, clocks);
    let visuals = scene.visuals();
    assert_eq!(visuals.len(), 2);
    assert_eq!((visuals[0].actor, visuals[1].actor), (hero, other));
    assert!(
        visuals
            .iter()
            .all(|v| v.name == crate::weapon_effects::SECOND_REBIRTH && v.looping)
    );
    for count in [0, 1, 3, u64::MAX, 2] {
        scene
            .records
            .get_mut(&other)
            .unwrap()
            .attributes
            .insert(23, count);
        scene.sync_role_status(hero, 0, false);
        assert_eq!(scene.visuals().len(), usize::from(count == 2));
    }
    scene.records.clear();
    scene.sync_role_status(0, 0, false);
    assert!(scene.visuals().is_empty());
}

#[test]
fn losing_the_last_speed_flag_never_reopens_a_finished_swing() {
    let mut scene = Scene::default();
    scene.sync_status(1, 0x840000);
    scene.sync_status(1, 0x40000);
    assert!(scene.attack_speed_ended.is_none());
    scene.sync_status(1, 0);
    let end = scene.attack_speed_ended.unwrap().0;
    let ms = std::time::Duration::from_millis;
    let base = ms(600);
    let start = end - ms(400);
    assert!(scene.swing_progress(start, base, end - ms(1)).is_some());
    assert_eq!(scene.swing_progress(start, base, end), None);
    assert_eq!(scene.swing_progress(end - ms(300), base, end), Some(0.5));
    assert_eq!(scene.swing_progress(end, base, end), Some(0.0));
    assert_eq!(scene.swing_progress(end, base, end + base), None);
    scene.sync_status(2, 0);
    assert!(scene.attack_speed_ended.is_none());
}

#[test]
fn persistent_effect_keeps_its_clock_until_received_status_clears() {
    let mut scene = Scene {
        status_catalog: Some(std::sync::Arc::new(
            sandbox_data::status_effect::Catalog::parse(
                b"00800000 Tornado NULL\n00040000 SuperSoldier NULL\n",
            )
            .unwrap(),
        )),
        ..Default::default()
    };
    scene.sync_status(42, 0x800000);
    let started = scene.visuals()[0].started;
    scene.sync_status(42, 0x800000 | 0x40);
    let visual = &scene.visuals()[0];
    assert_eq!(visual.started, started);
    assert_eq!(visual.name, "Tornado");
    assert!(visual.looping);
    assert!(visual.fixed_position.is_none());
    assert_eq!(visual.rotation, 0.);
    scene.sync_status(42, 0);
    assert!(scene.visuals().is_empty());
    scene.sync_status(43, 0x40000);
    assert_eq!(scene.visuals()[0].actor, 43);
}
#[test]
fn monster_kill_launches_rising_and_homing_soul_then_green_glow() {
    let now = Instant::now();
    let mut scene = Scene {
        local_identity: 1_000_001,
        ..Default::default()
    };
    let monster = Actor::new(
        sandbox_net::actors::Spawn {
            identity: 400_123,
            lookface: 1,
            flags: 0,
            guild: 0,
            rank: 0,
            equipment: [0; 5],
            colors: [0; 3],
            position: [440, 450],
            hair: 0,
            facing: 0,
            action: 100,
            health: 10,
            level: 1,
            names: vec!["Pheasant".into()],
            raw: Vec::new(),
        },
        now,
    );
    scene.records.insert(400_123, monster);
    let mut kill = sandbox_net::combat::Interaction::decode(
        &sandbox_net::combat::attack(1_000_001, 400_123, [440, 450]).unwrap(),
    )
    .unwrap();
    kill.kind = 14;
    scene
        .events
        .push((1, now, sandbox_net::combat::Event::Interaction(kill)));
    scene.intake_deaths([442.0, 452.0], 0, &|_| true);
    let at = |ms| now + std::time::Duration::from_millis(ms);
    scene.advance_souls([442.0, 452.0], at(750));
    let rising = scene.soul_visuals();
    assert_eq!(rising.len(), 1);
    assert_eq!(rising[0].name, SOUL_EFFECT);
    assert_eq!(rising[0].fixed_position, Some([440.0, 450.0]));
    assert!((rising[0].offset[1] + 50.0).abs() < 1.0);
    assert_eq!(rising[0].trail.len(), 13);
    assert_eq!(rising[0].trail[0], rising[0].offset);
    assert!(rising[0].trail[12][1] > rising[0].trail[0][1]);
    assert_eq!(
        rising[0].trail_texture.as_deref(),
        Some("c3/effect/soul/1.dds")
    );
    scene.advance_souls([442.0, 452.0], at(1500));
    assert_eq!(scene.soul_visuals()[0].offset, [0.0, -100.0]);
    scene.advance_souls([442.0, 452.0], at(1650));
    let flying = scene.soul_visuals();
    assert_eq!(flying.len(), 1);
    assert_eq!(flying[0].name, SOUL_EFFECT);
    // Four 32 ms updates, moving 3, 3, 4, 4 pixels toward the killer.
    assert_eq!(flying[0].offset, [0.0, -86.0]);
    assert_eq!(flying[0].trail.len(), 13);
    assert!(flying[0].trail[0] != flying[0].trail[12]);
    // A turn changes the head without rewriting the trail or advancing on redraw.
    scene.advance_souls([443.0, 451.0], at(1660));
    let turn = scene.soul_visuals();
    assert!(turn[0].offset[0] > 0.0);
    assert_eq!(turn[0].trail[1], flying[0].offset);
    scene.advance_souls([443.0, 451.0], at(1660));
    assert_eq!(scene.soul_visuals()[0].trail, turn[0].trail);
    scene.advance_souls([442.0, 452.0], at(2400));
    let arrived = scene.soul_visuals();
    assert_eq!(arrived.len(), 1);
    assert_eq!(arrived[0].name, SOUL_ARRIVAL_EFFECT);
    assert_eq!(arrived[0].actor, 1_000_001);
    assert!(!arrived[0].looping);
    scene.advance_souls([460.0, 452.0], at(2450));
    assert_eq!(scene.soul_visuals()[0].started, arrived[0].started);
    scene.advance_souls([460.0, 452.0], at(3500));
    assert!(scene.soul_visuals().is_empty());
}
#[test]
fn spirit_healing_plays_magic_action_and_hostile_spell_stuns_without_suppression() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/MagicType.dat").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).expect("5065 assets");
    let magic = std::sync::Arc::new(
        sandbox_data::magic::Catalog::parse(&assets.read("ini/MagicType.dat").unwrap()).unwrap(),
    );
    let model = crate::character::Character::load_preview(&mut assets, 3, 100).unwrap();
    let now = Instant::now();
    let mut scene = Scene {
        local_identity: 1_000_001,
        magic: Some(magic),
        ..Default::default()
    };
    scene.events.push((
        1,
        now,
        sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
            source_position: Some([100, 100]),
            actor: 1_000_001,
            position: [100, 100],
            skill: 1190,
            level: 0,
            targets: vec![(1_000_001, 300, 0)],
            raw: Vec::new(),
        }),
    ));
    let reaction = scene.reaction(
        1_000_001,
        [100., 100.],
        &model,
        now + std::time::Duration::from_millis(50),
    );
    assert_eq!(reaction.map(|(a, _)| a), Some(Action::Magic));
    // A nearby observer sees the same cast, then returns to the base pose.
    scene.local_identity = 1_000_002;
    let remote = |elapsed| scene.reaction(1_000_001, [100., 100.], &model, now + elapsed);
    let during = remote(std::time::Duration::from_millis(50));
    assert_eq!(during.map(|(a, _)| a), Some(Action::Magic));
    let after = model.duration(Action::Magic) + std::time::Duration::from_secs(1);
    assert!(remote(after).is_none());
    scene.local_identity = 1_000_001;

    // Hostile Thunder (1000, sort 1) while walking is NOT suppressed and yields a stun deadline.
    scene.events.push((
        2,
        now,
        sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
            source_position: Some([102, 102]),
            actor: 400_001,
            position: [100, 100],
            skill: 1000,
            level: 0,
            targets: vec![(1_000_001, 50, 0)],
            raw: Vec::new(),
        }),
    ));
    scene.intake_hits(Action::WalkLeft, [100., 100.], 0, &|_| true, &model, now);
    assert!(
        scene
            .take_local_spell_stun(&model, now + std::time::Duration::from_millis(250))
            .is_some()
    );
    let stun = scene.reaction(
        1_000_001,
        [100., 100.],
        &model,
        now + std::time::Duration::from_millis(250),
    );
    assert_eq!(stun.map(|(a, _)| a), Some(Action::Hit));
}
#[test]
fn take_local_spell_stun_waits_for_spell_impact_and_fires_once() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/MagicType.dat").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).expect("5065 assets");
    let magic = std::sync::Arc::new(
        sandbox_data::magic::Catalog::parse(&assets.read("ini/MagicType.dat").unwrap()).unwrap(),
    );
    let model =
        crate::character::Character::load_preview(&mut assets, 3, 100).expect("preview character");
    let now = std::time::Instant::now();
    let mut scene = Scene {
        local_identity: 1_000_001,
        magic: Some(magic),
        ..Default::default()
    };
    scene.events.push((
        1,
        now,
        sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
            source_position: Some([102, 102]),
            actor: 400_001,
            position: [100, 100],
            skill: 1000,
            level: 0,
            targets: vec![(1_000_001, 50, 0)],
            raw: Vec::new(),
        }),
    ));
    assert!(scene.take_local_spell_stun(&model, now).is_none());
    assert!(
        scene
            .take_local_spell_stun(&model, now + std::time::Duration::from_millis(250))
            .is_some()
    );
    // Polling again on the next frame must not re-trigger the same spell event.
    assert!(
        scene
            .take_local_spell_stun(&model, now + std::time::Duration::from_millis(300))
            .is_none()
    );
    if let sandbox_net::combat::Event::Spell(p) = &mut scene.events[0].2 {
        p.skill = 8000;
        p.targets.push((42, 1, 0));
    }
    scene.spell_stun_triggered.clear();
    assert!(scene.take_local_spell_stun(&model, now).is_none());
    // The vertical shot goes from y = -108 to -124, a 10 ms flight.
    let arrival = now + std::time::Duration::from_secs_f32(0.810);
    assert!(scene.take_local_spell_stun(&model, arrival).is_some());
    assert!(
        scene
            .take_local_spell_stun(&model, arrival + std::time::Duration::from_millis(149))
            .is_none()
    );
    let second = arrival + std::time::Duration::from_millis(150);
    assert!(scene.take_local_spell_stun(&model, second).is_some());
    assert!(scene.take_local_spell_stun(&model, second).is_none());
    assert_eq!(
        scene
            .reaction(400_001, [102., 102.], &model, now)
            .map(|a| a.0),
        Some(Action::Attack)
    );
    assert!(scene.reaction(42, [100., 100.], &model, second).is_none());

    // A later RapidFire pulse cannot stop a ghost or carry into the next life.
    for flags in [0x20, 0x420, 0x400, 0] {
        scene.sync_status(1_000_001, flags);
        scene.spell_stun_triggered.clear();
        assert!(scene.take_local_spell_stun(&model, second).is_none());
        let pose = scene.reaction(1_000_001, [100., 100.], &model, second);
        assert!(pose.is_none());
    }
    let fresh = Instant::now() + std::time::Duration::from_secs(1);
    scene.events[0].1 = fresh;
    assert!(
        scene
            .take_local_spell_stun(&model, fresh + (arrival - now))
            .is_some()
    );
}
#[test]
fn late_rapid_fire_and_scatter_keep_distinct_impact_clocks() {
    use sandbox_net::combat::{Event, SpellEffect};
    use std::time::Duration;

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/MagicType.dat").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let magic =
        sandbox_data::magic::Catalog::parse(&assets.read("ini/MagicType.dat").unwrap()).unwrap();
    let model = crate::character::Character::load_preview(&mut assets, 3, 100).unwrap();
    let target = 1_000_001;
    let mut scene = Scene {
        local_identity: target,
        magic: Some(std::sync::Arc::new(magic)),
        ..Default::default()
    };
    let key = (1, Instant::now());
    let mut spell = SpellEffect {
        actor: 1_000_002,
        source_position: Some([47, 64]),
        position: [51, 64],
        skill: 8000,
        level: 2,
        targets: vec![(target, 7, 0)],
        raw: Vec::new(),
    };
    let hits = scene.spell_numbers(key, &spell);
    assert_eq!(hits.len(), 4);
    for ((id, value, delay), (amount, ms)) in
        hits.iter().zip([(1, 877), (1, 1027), (1, 1177), (4, 1327)])
    {
        assert_eq!((*id, *value), (target, amount));
        assert_eq!((delay * 1000.).round() as u32, ms);
    }
    scene
        .events
        .push((key.0, key.1, Event::Spell(spell.clone())));
    // Skip three impacts. The final interruption expires on its original clock.
    let last = key.1 + Duration::from_secs_f32(hits[0].2) + Duration::from_millis(450);
    let late = last + Duration::from_millis(10);
    assert_eq!(
        scene.take_local_spell_stun(&model, late),
        Some(last + sandbox_net::combat::locomotion_duration(model.duration(Action::Hit), 0))
    );
    assert_eq!(scene.spell_stun_triggered.get(&1), Some(&3));
    assert!(scene.take_local_spell_stun(&model, late).is_none());
    let mut digits = Vec::new();
    scene.visible_numbers(key, &spell, 1.63, &mut digits);
    assert_eq!(digits.len(), 4);
    assert_eq!(digits[3].3, Some(3));
    assert!(digits[3].2 < 0.01);

    spell.skill = 8001;
    spell.level = 0;
    spell.targets.push((42, 2, 0));
    let key = (2, Instant::now());
    scene.events = vec![(key.0, key.1, Event::Spell(spell.clone()))];
    scene.siege_tiles.insert(42, [55, 64]);
    scene.steer([51., 64.], key.1);
    let visuals = scene.visuals();
    assert_eq!(
        visuals.iter().filter(|v| v.name == "@rapid-arrow").count(),
        2
    );
    assert!(!visuals.iter().any(|v| v.name == "fire-bomb"));
    assert!(scene.bow_swing(&spell));
    assert!(scene.spell_sounds(&spell).is_empty());
    scene.siege_tiles.clear();
    scene.steer([60., 64.], key.1);
    digits.clear();
    scene.visible_numbers(key, &spell, 1.17, &mut digits);
    assert!(digits.is_empty());
    scene.visible_numbers(key, &spell, 1.18, &mut digits);
    assert_eq!(digits.len(), 1);
    assert_eq!(
        (digits[0].0, digits[0].1, digits[0].3),
        (target, 7, Some(0))
    );
    digits.clear();
    scene.visible_numbers(key, &spell, 1.27, &mut digits);
    assert_eq!(digits.len(), 2);
    assert_eq!((digits[1].0, digits[1].1), (42, 2));
    assert!(digits[1].2 < 0.01);
    spell.targets.clear();
    assert!(scene.spell_numbers(key, &spell).is_empty());
}

#[test]
fn normal_bow_shot_pairs_one_write_with_one_result_and_keeps_server_repeats() {
    use sandbox_net::combat::{Event, Interaction};
    use std::time::Duration;
    let now = Instant::now();
    let mut scene = Scene {
        local_identity: 1,
        ..Default::default()
    };
    scene.siege_tiles.insert(42, [51, 64]);
    let shot = Interaction {
        swing: Default::default(),
        server_swing: false,
        timestamp: 0,
        actor: 1,
        target: 42,
        position: [47, 64],
        kind: 25,
        value: 0,
        extra: 0,
        raw: vec![],
    };
    let arrows = |s: &Scene| {
        s.visuals()
            .iter()
            .filter(|v| v.name == "@rapid-arrow")
            .count()
    };
    scene
        .events
        .push((1, now, Event::AttackStarted(shot.clone())));
    scene.steer([47., 64.], now);
    assert_eq!(arrows(&scene), 1);
    let receipt = now + Duration::from_millis(100);
    scene
        .events
        .push((2, receipt, Event::Interaction(shot.clone())));
    scene.steer([47., 64.], receipt);
    assert_eq!(arrows(&scene), 1);
    // (22, -60) to (128, 4) spans 123 pixels. Receipt took 100 ms.
    assert!((scene.arrow_delay((2, receipt), 42) - 0.776875).abs() < 0.00001);
    scene
        .events
        .push((3, receipt, Event::Interaction(shot.clone())));
    scene.steer([47., 64.], receipt);
    assert_eq!(arrows(&scene), 2);
    scene.events = vec![(
        4,
        receipt,
        Event::Interaction(Interaction {
            actor: 42,
            target: 1,
            ..shot.clone()
        }),
    )];
    scene.steer([47., 64.], receipt);
    assert_eq!(arrows(&scene), 1);
    assert_eq!(scene.bow_shots.len(), 1);
    scene.events = vec![(
        5,
        receipt,
        Event::Interaction(Interaction { target: 0, ..shot }),
    )];
    scene.steer([47., 64.], receipt);
    assert_eq!(arrows(&scene), 0);
}

#[test]
fn rapid_fire_only_queues_hits_that_land_during_the_current_visit() {
    use sandbox_net::combat::SpellEffect;
    use std::time::Duration;

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/MagicType.dat").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let magic =
        sandbox_data::magic::Catalog::parse(&assets.read("ini/MagicType.dat").unwrap()).unwrap();
    let mut scene = Scene {
        magic: Some(std::sync::Arc::new(magic)),
        ..Default::default()
    };
    let target = 1_000_001u32;
    let mut raw = [0_u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&target.to_le_bytes());
    raw[8..12].copy_from_slice(&1003_u32.to_le_bytes());
    let spell = SpellEffect {
        actor: 1_000_002,
        source_position: Some([47, 64]),
        position: [51, 64],
        skill: 8000,
        level: 2,
        targets: vec![(target, 40, 0)],
        raw: Vec::new(),
    };
    let now = Instant::now();
    // Impacts at 877/1027/1177/1327 ms. All digits would still be in range.
    for (ms, expected) in [(0, vec![0, 1, 2, 3]), (1100, vec![2, 3]), (2272, vec![])] {
        scene.replace(Vec::new());
        scene.replace(vec![Actor::new(
            sandbox_net::actors::Spawn::decode(&raw).unwrap(),
            now + Duration::from_millis(ms),
        )]);
        let mut numbers = Vec::new();
        scene.visible_numbers((1, now), &spell, 2.272, &mut numbers);
        assert_eq!(
            numbers.iter().filter_map(|n| n.3).collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn remote_rapid_fire_cannot_interrupt_ghost_or_revived_player() {
    use sandbox_net::combat::{Event, SpellEffect};
    use std::time::Duration;

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/MagicType.dat").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let magic =
        sandbox_data::magic::Catalog::parse(&assets.read("ini/MagicType.dat").unwrap()).unwrap();
    let model = crate::character::Character::load_preview(&mut assets, 3, 100).unwrap();
    let now = Instant::now();
    let target = 1_000_001u32;
    let mut raw = [0_u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&target.to_le_bytes());
    raw[8..12].copy_from_slice(&1003_u32.to_le_bytes());
    let mut scene = Scene {
        local_identity: 1_000_002,
        magic: Some(std::sync::Arc::new(magic)),
        ..Default::default()
    };
    scene.replace(vec![Actor::new(
        sandbox_net::actors::Spawn::decode(&raw).unwrap(),
        now,
    )]);
    let spell = Event::Spell(SpellEffect {
        actor: 1_000_003,
        source_position: Some([102, 102]),
        position: [100, 100],
        skill: 8000,
        level: 0,
        targets: vec![(target, 50, 0)],
        raw: Vec::new(),
    });
    scene.events.push((1, now, spell.clone()));
    let pulse = now + Duration::from_millis(975);
    let pose = |s: &Scene| s.reaction(target, [100., 100.], &model, pulse).map(|p| p.0);
    assert_eq!(pose(&scene), Some(Action::Hit));
    for (ms, flags) in [(10, 0x20), (30, 0x400), (60, 0)] {
        scene
            .records
            .get_mut(&target)
            .unwrap()
            .status_flags(flags, now + Duration::from_millis(ms));
    }
    assert_eq!(pose(&scene), None);
    scene
        .events
        .push((2, pulse - Duration::from_millis(825), spell));
    assert_eq!(pose(&scene), Some(Action::Hit));
    scene
        .records
        .get_mut(&target)
        .unwrap()
        .status_flags(0x400, pulse);
    assert_eq!(pose(&scene), None);
}

#[test]
fn msk_map_object_textures_resolve_sibling_dds() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("data.wdf").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).expect("5065 assets");
    let img = assets
        .image("data/map/mapobj/plain/plain/bridge05.msk")
        .expect("bridge05.msk should resolve sibling .dds");
    assert_eq!(img.dimensions(), (512, 512));
    assert!(img.pixels().any(|p| p[3] == 0));
    assert!(img.pixels().any(|p| p[3] == 255));
}

#[test]
fn unarmed_swing_matches_recorded_upper_body_spans() {
    // Original flight54/repeat54 crops, measured in columns 94..221.
    // Sample the authored frame, independent of capture stalls.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&1_000_002u32.to_le_bytes());
    raw[8..12].copy_from_slice(&11003u32.to_le_bytes());
    let spawn = sandbox_net::actors::Spawn::decode(&raw).unwrap();
    let model = Character::load_actor(&mut assets, &spawn).unwrap();
    for (action, frame, count, left, right) in [
        (Action::Attack, 7, 31, 37u32, 102u32),
        (Action::Attack, 10, 31, 26, 96),
        (Action::Attack, 26, 31, 48, 92),
        (Action::CombatIdle, 0, 21, 42, 81),
        (Action::Idle, 5, 42, 46, 87),
    ] {
        let batches = model
            .parts
            .iter()
            .map(|part| {
                let vertices = model.vertices(
                    part,
                    0.,
                    action,
                    -std::f32::consts::TAU,
                    Some(frame as f32 / count as f32),
                );
                crate::paperdoll::Batch {
                    texture: part.texture.clone(),
                    blend: crate::weapon_effects::Blend::Alpha,
                    depth_write: true,
                    vertices: part
                        .mesh
                        .opaque_indices
                        .iter()
                        .chain(&part.mesh.alpha_indices)
                        .map(|i| {
                            let ([x, y, z], uv) = vertices[*i as usize];
                            ([x + 65., y + 142., z], uv, 1.)
                        })
                        .collect(),
                }
            })
            .collect();
        let image = crate::paperdoll::render_batches(&mut assets, batches, [128, 180]).unwrap();
        let span = image
            .enumerate_pixels()
            .filter(|(_, y, p)| {
                (55..=108).contains(y)
                    && p[3] >= 128
                    && p[0].saturating_sub(p[2]) > 32
                    && p[0].saturating_sub(p[1]) > 14
            })
            .fold((128u32, 0u32), |(lo, hi), (x, _, _)| (lo.min(x), hi.max(x)));
        assert!(
            span.0.abs_diff(left) <= 2 && span.1.abs_diff(right) <= 2,
            "{action:?} frame {frame} span {span:?}"
        );
    }
}

#[test]
fn remote_counterattack_replaces_a_physical_reaction_but_not_a_later_impact() {
    use sandbox_net::combat::{Event, Interaction};
    use std::time::Duration;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    let id = 1_000_002u32;
    raw[4..8].copy_from_slice(&id.to_le_bytes());
    raw[8..12].copy_from_slice(&11003u32.to_le_bytes());
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut actor = Actor::new(sandbox_net::actors::Spawn::decode(&raw).unwrap(), start);
    let model = Character::load_actor(&mut assets, &actor.spawn).unwrap();
    let map = crate::map::Map::load(&mut assets, 1038).unwrap();
    let mut scene = Scene::default();
    let reaction = |kind, value| {
        Event::Interaction(Interaction {
            swing: Default::default(),
            server_swing: false,
            timestamp: 0,
            actor: 415145,
            target: id,
            position: [73, 75],
            kind,
            value,
            extra: 0,
            raw: Vec::new(),
        })
    };
    scene.replace(vec![actor.clone()]);
    scene.events.push((1, start, reaction(2, 55)));
    assert_eq!(
        scene.pose(&actor, &model, at(200), &map).action,
        Action::Hit
    );
    actor.motion = Motion::Attack(2);
    actor.facing = 7;
    actor.changed = at(300);
    actor.last_swing = Some(actor.changed);
    scene.replace(vec![actor.clone()]);
    for value in [0, 55] {
        scene.events[0].2 = reaction(2, value);
        let pose = scene.pose(&actor, &model, at(333), &map);
        assert_eq!(pose.action, Action::Attack);
        assert!((pose.progress.unwrap() - 1. / 31.).abs() < 0.001);
    }
    scene.events.push((2, at(350), reaction(2, 0)));
    assert_eq!(
        scene.pose(&actor, &model, at(400), &map).action,
        Action::Hurt
    );
    scene.events = vec![(3, start, reaction(25, 12))];
    assert_eq!(
        scene.pose(&actor, &model, at(799), &map).action,
        Action::Attack
    );
    assert_eq!(
        scene.pose(&actor, &model, at(801), &map).action,
        Action::Hit
    );
}

#[test]
fn remote_unarmed_stance_yields_to_movement_and_expires_from_the_last_swing() {
    use std::time::Duration;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&1_000_002u32.to_le_bytes());
    raw[8..12].copy_from_slice(&11003u32.to_le_bytes());
    let start = Instant::now();
    let mut actor = Actor::new(sandbox_net::actors::Spawn::decode(&raw).unwrap(), start);
    actor.motion = Motion::Attack(2);
    actor.last_swing = Some(start);
    actor.facing = 7;
    let model = Character::load_actor(&mut assets, &actor.spawn).unwrap();
    let sample = |actor: &Actor, ms| {
        pose(
            actor,
            &model,
            start + Duration::from_millis(ms),
            Fall::plain(Action::Dead, Action::Corpse),
        )
    };
    assert_eq!(sample(&actor, 1).action, Action::Attack);
    let stance = sample(&actor, 2_000);
    assert_eq!(stance.action, Action::CombatIdle);
    let body = |action| model.vertices(&model.parts[0], 0., action, stance.facing, Some(0.));
    assert_ne!(body(Action::Idle), body(stance.action));
    actor.motion = Motion::Walk(false);
    actor.changed = start + Duration::from_secs(3);
    actor.position = [1, 0];
    assert!(sample(&actor, 3_001).action.is_locomotion());
    assert_eq!(sample(&actor, 5_000).action, Action::CombatIdle);
    // The last network motion can still be Jump while standby loops.
    let map = crate::map::Map::load(&mut assets, 1038).unwrap();
    let scene = Scene::default();
    actor.motion = Motion::Jump;
    actor.changed = start + Duration::from_secs(5);
    actor.from = [73, 75];
    actor.position = [79, 75];
    actor.facing = 6;
    let jumped = |ms| scene.pose(&actor, &model, start + Duration::from_millis(ms), &map);
    assert_eq!(jumped(5_050).action, Action::Jump);
    assert!(jumped(5_050).height > 0.);
    assert!((jumped(5_050).facing - 2_f32.atan()).abs() < 0.001);
    let landed = jumped(8_000);
    assert_eq!(landed.action, Action::CombatIdle);
    assert_eq!(landed.height, 0.);
    assert_eq!(landed.position, [79., 75.]);
    assert_eq!(landed.facing, -7. * std::f32::consts::FRAC_PI_4);
    // The original server sent action zero for PlayAlpha's idle spawn.
    actor.motion = Motion::Social(0);
    assert_eq!(sample(&actor, 9_999).action, Action::CombatIdle);
    assert_eq!(sample(&actor, 10_000).action, Action::Idle);
    actor.motion = Motion::Attack(2);
    actor.changed = start + Duration::from_secs(9);
    actor.last_swing = Some(actor.changed);
    assert_eq!(sample(&actor, 12_000).action, Action::CombatIdle);
    let idle = sample(&actor, 19_000);
    assert_eq!((idle.action, idle.progress), (Action::Idle, None));
}

#[test]
fn fly_lifts_both_views_and_resets_on_respawn() {
    use std::time::Duration;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&1_000_002u32.to_le_bytes());
    raw[8..12].copy_from_slice(&11003u32.to_le_bytes());
    let mut actor = Actor::new(
        sandbox_net::actors::Spawn::decode(&raw).unwrap(),
        Instant::now(),
    );
    actor.spawn.flags = 0x0800_0000;
    actor.spawn.equipment[3] = 500009;
    let model = Character::load_actor(&mut assets, &actor.spawn).unwrap();
    let map = crate::map::Map::load(&mut assets, 1038).unwrap();
    // Status edges on an already visible archer, independent of the lift tick.
    let start = Instant::now();
    let flying = 0x0800_0000;
    let up = Lift::sync(None, Some(0), flying, start).unwrap();
    let mid = start + model.duration(Action::Takeoff) / 2;
    let repeated = Lift::sync(Some(up), Some(flying), flying, mid).unwrap();
    let (clip, p) = repeated.transition_pose(Action::Idle, &model, mid).unwrap();
    assert_eq!(clip, Action::Takeoff);
    assert!((p - 0.5).abs() < 0.001);
    assert!(up.transition_pose(Action::Attack, &model, mid).is_none());
    assert!(
        up.transition_pose(Action::Idle, &model, start + model.duration(clip))
            .is_none()
    );
    let end = start + Duration::from_secs(2);
    let down = Lift::sync(Some(up), Some(flying), 0, end).unwrap();
    assert_eq!(
        down.transition_pose(Action::Idle, &model, end),
        Some((Action::Land, 0.))
    );
    assert!(down.transition_pose(Action::RunLeft, &model, end).is_none());
    assert!(
        Lift::sync(None, None, flying, start)
            .unwrap()
            .transition_pose(Action::Idle, &model, start)
            .is_none()
    );
    assert!(
        Lift::sync(Some(up), Some(flying), 0x20, end)
            .unwrap()
            .transition_pose(Action::Idle, &model, end)
            .is_none()
    );
    let mut scene = Scene::default();
    scene.sync_status(1_000_001, actor.spawn.flags);
    scene.replace(vec![actor.clone()]);
    let now = Instant::now() + Duration::from_secs(1);
    actor.motion = Motion::Attack(2);
    actor.changed = now;
    assert_eq!(
        scene.pose(&actor, &model, now, &map).action,
        Action::FlyAttack
    );
    actor.motion = Motion::Jump;
    actor.from = [73, 75];
    actor.position = [79, 81];
    let jump = scene.pose(&actor, &model, now + Duration::from_millis(50), &map);
    assert_eq!((jump.action, jump.height), (Action::FlyMove, 100.));
    assert_eq!(scene.hero_height(&model, now, 15.), 100.);
    assert_eq!(
        scene
            .hero_combat_pose(Action::Idle, None, [0., 0.], 0., &model, false, 100, now)
            .0,
        Action::FlyIdle
    );
    // Start both clocks in the past so death samples an elevated role,
    // without waiting for wall-clock animation ticks.
    let up = Lift::update(
        None,
        actor.spawn.flags,
        Instant::now() - Duration::from_secs(1),
    );
    let expiry = Instant::now();
    let down = Lift::update(up, 0, expiry);
    scene.local_lift = down;
    scene.local_flags = 0;
    scene
        .remote_lifts
        .insert(actor.spawn.identity, down.unwrap());
    actor.spawn.flags = 0;
    actor.changed = expiry;
    let during = expiry + Duration::from_millis(66);
    let jumping = scene.pose(&actor, &model, during, &map);
    assert_eq!(jumping.action, Action::Jump);
    assert!(jumping.height > 88.);
    assert_eq!(scene.hero_height(&model, during, 15.), 103.);
    actor.motion = Motion::Social(0);
    for (time, expected) in [
        (during, Action::FlyIdle),
        (expiry + Duration::from_secs(1), Action::Idle),
    ] {
        assert_eq!(scene.pose(&actor, &model, time, &map).action, expected);
        assert_eq!(
            scene
                .hero_combat_pose(Action::Idle, None, [0., 0.], 0., &model, false, 100, time)
                .0,
            expected
        );
    }
    actor.spawn.flags = 0x0800_0000;
    scene.local_lift = up;
    scene.remote_lifts.insert(actor.spawn.identity, up.unwrap());
    actor.motion = Motion::Dead;
    actor.changed = Instant::now();
    scene.replace(vec![actor.clone()]);
    scene.sync_status(1_000_001, 0x20);
    let at = scene.life.fallen.unwrap();
    let dying = scene.pose(&actor, &model, actor.changed, &map);
    assert_eq!((dying.action, dying.height), (Action::FlyDead, 100.));
    assert_eq!(dying.position, [79., 81.]);
    assert_eq!(
        scene.life_pose(at, 0, Action::Idle, &model),
        Some((Action::FlyDead, 0.))
    );
    assert_eq!(scene.hero_height(&model, at, 0.), 100.);
    actor.spawn.flags = 0x20;
    scene.replace(vec![actor.clone()]);
    let end = at + model.duration(Action::FlyDead) + Duration::from_secs(1);
    let landed = scene.pose(&actor, &model, end, &map);
    assert_eq!((landed.action, landed.height), (Action::Corpse, 0.));
    assert_eq!(
        scene.life_pose(end, 0, Action::Idle, &model).unwrap().0,
        Action::Corpse
    );
    actor.visible_since += Duration::from_secs(1);
    actor.spawn.flags = 0;
    actor.motion = Motion::Social(0);
    scene.replace(vec![actor.clone()]);
    scene.sync_status(1_000_003, 0);
    assert_eq!(scene.pose(&actor, &model, now, &map).height, 0.);
    assert_eq!(scene.hero_height(&model, now, 15.), 15.);
}

#[test]
fn cyclone_weapon_procs_do_not_restart_or_extend_hero_swing() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/MagicType.dat").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).expect("5065 assets");
    let magic = std::sync::Arc::new(
        sandbox_data::magic::Catalog::parse(&assets.read("ini/MagicType.dat").unwrap()).unwrap(),
    );
    let model =
        crate::character::Character::load_preview(&mut assets, 3, 100).expect("preview character");
    let now = Instant::now();
    let mut scene = Scene {
        local_identity: 1_000_001,
        local_flags: 0x800000,
        magic: Some(magic),
        ..Default::default()
    };
    let attack_dur = sandbox_net::combat::attack_duration(model.duration(Action::Attack), 0x800000);
    let half = attack_dur / 2;

    // 1. Passive 401 proc (Phoenix 5030) arriving mid-swing must not reset progress to 0.
    scene.events.push((
        1,
        now,
        sandbox_net::combat::Event::AttackStarted(sandbox_net::combat::Interaction {
            swing: Default::default(),
            server_swing: false,
            timestamp: 0,
            actor: 1_000_001,
            target: 400_001,
            position: [100, 100],
            kind: 2,
            value: 0,
            extra: 0,
            raw: Vec::new(),
        }),
    ));
    scene.events.push((
        2,
        now + half,
        sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
            source_position: Some([100, 100]),
            actor: 1_000_001,
            position: [100, 101],
            skill: 5030,
            level: 0,
            targets: vec![(400_001, 200, 0)],
            raw: Vec::new(),
        }),
    ));
    let (act, prog, _) = scene.hero_combat_pose(
        Action::Idle,
        None,
        [100., 100.],
        0.0,
        &model,
        false,
        100,
        now + half,
    );
    assert_eq!(act, Action::Attack);
    assert!(prog.unwrap_or(0.0) > 0.45);
    let pose = |scene: &Scene, elapsed| {
        scene
            .hero_combat_pose(
                Action::Idle,
                None,
                [100., 100.],
                0.0,
                &model,
                false,
                100,
                now + elapsed,
            )
            .0
    };
    assert_eq!(pose(&scene, attack_dur), Action::CombatIdle);
    // The passive 401 must preserve each selected clip and its own duration.
    for swing in [
        sandbox_net::combat::Swing::Second,
        sandbox_net::combat::Swing::Third,
        sandbox_net::combat::Swing::Fourth,
    ] {
        let sandbox_net::combat::Event::AttackStarted(p) = &mut scene.events[0].2 else {
            unreachable!()
        };
        p.swing = swing;
        let selected = Action::swing(swing);
        let duration =
            sandbox_net::combat::attack_duration(model.duration(selected), scene.local_flags);
        assert_eq!(pose(&scene, half), selected);
        assert_eq!(pose(&scene, duration), Action::CombatIdle);
    }
    let sandbox_net::combat::Event::AttackStarted(p) = &mut scene.events[0].2 else {
        unreachable!()
    };
    p.swing = sandbox_net::combat::Swing::First;
    scene.local_flags = 0;
    scene.attack_speed_ended = Some((now + attack_dur, 0x800000));
    assert_eq!(pose(&scene, attack_dur), Action::CombatIdle);
    scene.local_flags = 0x800000;
    scene.attack_speed_ended = None;

    // 2. Passive 403 proc (WideStrike 1250) aligns to AttackStarted clock and finishes under Cyclone duration.
    scene.events.pop();
    scene.events.push((
        3,
        now + half,
        sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
            source_position: Some([100, 100]),
            actor: 1_000_001,
            position: [100, 101],
            skill: 1250,
            level: 0,
            targets: vec![(400_001, 200, 0)],
            raw: Vec::new(),
        }),
    ));
    let (act_spin, prog_spin, _) = scene.hero_combat_pose(
        Action::Idle,
        None,
        [100., 100.],
        0.0,
        &model,
        false,
        100,
        now + half,
    );
    assert_eq!(act_spin, Action::Spin);
    let spin_dur = sandbox_net::combat::attack_duration(model.duration(Action::Spin), 0x800000);
    let expected_spin = half.as_secs_f32() / spin_dur.as_secs_f32();
    assert!((prog_spin.unwrap_or(0.0) - expected_spin).abs() < 0.01);
    assert_eq!(pose(&scene, spin_dur.max(attack_dur)), Action::CombatIdle);
    assert_eq!(
        pose(&scene, std::time::Duration::from_millis(9999)),
        Action::CombatIdle
    );
    assert_eq!(
        pose(&scene, std::time::Duration::from_secs(10)),
        Action::Idle
    );
}
