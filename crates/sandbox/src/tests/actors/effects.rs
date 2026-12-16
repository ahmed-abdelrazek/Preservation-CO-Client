use super::*;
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
    let rising = scene.soul_visuals([442.0, 452.0], now + std::time::Duration::from_millis(750));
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
    let flying = scene.soul_visuals([442.0, 452.0], now + std::time::Duration::from_millis(1650));
    assert_eq!(flying.len(), 1);
    assert_eq!(flying[0].name, SOUL_EFFECT);
    assert!(flying[0].offset[1] > -100.0);
    assert_eq!(flying[0].trail.len(), 13);
    assert!(flying[0].trail[0] != flying[0].trail[12]);
    let arrived = scene.soul_visuals([442.0, 452.0], now + std::time::Duration::from_millis(2400));
    assert_eq!(arrived.len(), 1);
    assert_eq!(arrived[0].name, SOUL_ARRIVAL_EFFECT);
    assert_eq!(arrived[0].actor, 1_000_001);
    assert!(!arrived[0].looping);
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
    assert!(scene.take_local_spell_stun(&model, now).is_some());
    assert!(
        scene
            .take_local_spell_stun(&model, now + std::time::Duration::from_millis(149))
            .is_none()
    );
    let second = now + std::time::Duration::from_millis(150);
    assert!(scene.take_local_spell_stun(&model, second).is_some());
    assert!(scene.take_local_spell_stun(&model, second).is_none());
    assert_eq!(
        scene
            .reaction(400_001, [102., 102.], &model, now)
            .map(|a| a.0),
        Some(Action::RapidFire)
    );
    assert!(scene.reaction(42, [100., 100.], &model, second).is_none());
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
}
