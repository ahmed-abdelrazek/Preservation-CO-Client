use super::*;

#[test]
fn held_arrow_only_appears_in_native_bow_attack_poses() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let appearance = Appearance {
        name: "Archer".into(),
        hair: 0,
        health: 100,
        items: vec![
            Gear {
                slot: 4,
                kind: 500_209,
                color: 0,
            },
            Gear {
                slot: 5,
                kind: 1_050_001,
                color: 0,
            },
        ],
    };
    let role = Character::load_with_profession(&mut assets, 3, None, Some(&appearance)).unwrap();
    let [bow, arrow] = role.weapons.as_slice() else {
        panic!("missing bow or arrow")
    };
    assert_eq!(arrow.socket, "v_r_weapon");
    for action in Action::ALL {
        assert!(role.track_visible(bow.track, action));
        assert_eq!(
            role.track_visible(arrow.track, action),
            matches!(
                action,
                Action::Attack
                    | Action::AttackSecond
                    | Action::Spin
                    | Action::AttackFourth
                    | Action::FlyAttack
                    | Action::RapidFire
            ),
            "{action:?}"
        );
    }
    let trojan = Character::load_preview(&mut assets, 3, 10).unwrap();
    assert!(trojan.track_visible(trojan.weapons[1].track, Action::Idle));
}

#[test]
fn cool_layers_stay_upright_when_the_wearer_turns() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/3DEffect.ini").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let action = Action::Social(sandbox_net::social::Social::Cool);
    for profession in [10, 20, 40, 100] {
        for body in 1..=4 {
            let role = Character::load_preview(&mut assets, body, profession).unwrap();
            let mesh = |p, angle| role.vertices(p, 0.85, action, angle, Some(1.));
            let particles = |p, angle| role.particle_vertices(p, 0.85, action, angle, Some(1.));
            let turn = -std::f32::consts::FRAC_PI_4;
            assert_ne!(mesh(&role.parts[0], 0.), mesh(&role.parts[0], turn));
            // Standalone effects are full size, the armor variant included.
            for effect in [&role.cool, &role.cool_full] {
                let effect = effect.as_ref().unwrap();
                assert!(effect.sample(Action::Idle, Some(effect.delay)).is_none());
                for part in &effect.parts {
                    assert_eq!(part.effect.as_ref().unwrap().projection_scale, 1.);
                    assert_eq!(mesh(part, 0.), mesh(part, turn));
                }
                for emitter in &effect.particles {
                    assert_eq!(emitter.timing.projection_scale, 1.);
                    assert_eq!(particles(emitter, 0.), particles(emitter, turn));
                }
            }
        }
    }
}

#[test]
fn low_super_club_and_whip_glows_do_not_paint_black_padding() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/3DEffect.ini").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let catalog = crate::weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures = IdPathCatalog::parse(&assets.read("ini/3dtexture.ini").unwrap());
    for item in [480009, 480019, 480029, 440009, 440019] {
        let (parts, _) = catalog.parts(&mut assets, item, 1, &textures).unwrap();
        assert!(!parts.is_empty());
        for part in parts {
            assert_eq!(
                part.effect.unwrap().blend,
                crate::weapon_effects::Blend::Additive
            );
        }
    }
    assert!(
        catalog
            .parts(&mut assets, 480008, 1, &textures)
            .unwrap()
            .0
            .is_empty()
    );
}
#[test]
fn ghost_cache_requires_server_confirmation_and_respects_explicit_transforms() {
    for (look, body) in [(1003, 98), (1004, 98), (2001, 99), (2002, 99)] {
        assert_eq!(Character::ghost_body(look, 0x20), None);
        assert_eq!(Character::ghost_body(look, 0x420), Some(body));
        assert_eq!(
            Character::ghost_body(body * 10_000_000 + look, 0),
            Some(body)
        );
    }
    assert_eq!(Character::ghost_body(990_001_003, 0x420), Some(99));
    assert_eq!(Character::ghost_body(110_001_003, 0x420), None);
    assert_eq!(Character::ghost_body(u32::MAX, 0x400), None);
}
#[test]
fn completed_foot_and_attachment_tracks_never_wrap_to_the_first_frame() {
    for count in [0, 1, 2, 8, 16, 32, 120, 1024] {
        assert_eq!(step_frame(0.0, count), 0.0);
        assert_eq!(step_frame(1.0, count), count.saturating_sub(1) as f32);
        assert!(step_frame(0.99999, count) < count.max(1) as f32);
    }
}
#[test]
fn transformed_players_and_creatures_keep_distinct_appearances_through_turns() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&400001u32.to_le_bytes());
    let mut spawn = sandbox_net::actors::Spawn::decode(&raw).unwrap();
    // The same 273 body can be selected by a monster or a transform.
    for (id, look, name, body, scale) in [
        (400001, 900, "Guard1", 900, 1.),
        (415152, 104, "Pheasant", 104, 0.6),
        (400002, 273, "WaterLord", 273, 1.),
        (4983956, 2_730_011_003, "Player", 273, 1.),
        (4983956, 3_670_011_003, "Player", 367, 1.2),
        (4983956, 2_420_011_003, "Player", 242, 1.3),
    ] {
        spawn.identity = id;
        spawn.lookface = look;
        spawn.names = vec![name.into()];
        if spawn.human() {
            spawn.hair = 810;
            spawn.equipment = [0, 111009, 131009, 410009, 0];
        }
        let model = Character::load_actor(&mut assets, &spawn).unwrap();
        assert_eq!(
            (model.body_id, model.display_scale),
            (body, scale),
            "{look}"
        );
        assert!(!model.has_head_part);
        assert!(!model.parts.is_empty());
        if spawn.human() {
            assert_eq!(model.parts.len(), 1);
        }
        for part in &model.parts {
            assets.image(&part.texture).unwrap();
            for action in [
                Action::Idle,
                Action::RunLeft,
                Action::RunRight,
                Action::Attack,
                Action::Dead,
            ] {
                for direction in 0..8 {
                    let angle = direction as f32 * std::f32::consts::FRAC_PI_4;
                    for progress in [0., 0.5, 1.] {
                        let vertices = model.vertices(part, 0., action, angle, Some(progress));
                        assert!(!vertices.is_empty(), "{look}");
                        assert!(
                            vertices
                                .iter()
                                .all(|(p, uv)| p.iter().chain(uv).all(|v| v.is_finite())),
                            "{look}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn divine_hare_forms_replace_equipment_and_restore_the_human_after_expiry() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    // Run61, skill 1350 at levels 0 and 4. Only the server look changes.
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&4_983_956u32.to_le_bytes());
    raw[8..12].copy_from_slice(&11_003u32.to_le_bytes());
    let mut spawn = sandbox_net::actors::Spawn::decode(&raw).unwrap();
    for (body, scale, helmet, hair) in [(207u32, 1., 0, 810), (267, 1.1, 111_009, 610)] {
        spawn.hair = hair;
        spawn.equipment = [0, helmet, 131_009, 0, 0];
        let human = Character::load_actor(&mut assets, &spawn).unwrap();
        assert!(human.has_head_part);
        spawn.lookface = body * 10_000_000 + 11_003;
        let form = Character::load_actor(&mut assets, &spawn).unwrap();
        assert_eq!((form.body_id, form.display_scale), (body, scale));
        assert!(!form.has_head_part);
        assert_eq!(form.parts.len(), 1);
        let part = &form.parts[0];
        assert!(
            part.texture.ends_with(&format!("{body}000000.dds")),
            "{}",
            part.texture
        );
        for action in [
            Action::Idle,
            Action::RunLeft,
            Action::RunRight,
            Action::Jump,
            Action::Attack,
            Action::Dead,
        ] {
            for progress in [0., 0.5, 1.] {
                let vertices = form.vertices(part, 0., action, 0., Some(progress));
                assert!(!vertices.is_empty());
                assert!(
                    vertices
                        .iter()
                        .all(|(xyz, _)| xyz.iter().all(|v| v.is_finite()))
                );
            }
        }
        spawn.lookface = 11_003;
        let restored = Character::load_actor(&mut assets, &spawn).unwrap();
        assert_eq!((restored.body_id, restored.display_scale), (3, 1.));
        assert!(restored.has_head_part);
        let textures = |c: &Character| {
            c.parts
                .iter()
                .map(|p| p.texture.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(textures(&restored), textures(&human));
    }
}

#[test]
fn ghost_transform_lookface_and_flag_pick_native_ghost_bodies() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    assert_eq!(
        Character::transform_look(&mut assets, 980_001_003, 0x420),
        Some((98, 1.0))
    );
    assert_eq!(
        Character::transform_look(&mut assets, 990_002_001, 0x420),
        Some((99, 1.0))
    );
    assert_eq!(
        Character::transform_look(&mut assets, 2001, 0x400),
        Some((99, 1.0))
    );
    assert_eq!(
        Character::transform_look(&mut assets, 1003, 0x400),
        Some((98, 1.0))
    );
    assert_eq!(Character::transform_look(&mut assets, 1003, 0), None);
}

#[test]
fn resolve_head_key_matches_roleview_armet_and_garment_rules() {
    // Normal helmet uses its kind rounded to 10.
    assert_eq!(
        resolve_head_key(Some(111_009), None, Some(130_109), 10),
        Some(111_000)
    );
    // Native fallback armet families (117/118/177/178/141/142) and 112x8x fall back to hair.
    for family in [117, 118, 177, 178, 141, 142] {
        assert_eq!(
            resolve_head_key(Some(family * 1000 + 19), None, None, 25),
            Some(119_025)
        );
    }
    assert_eq!(
        resolve_head_key(Some(112_089), None, None, 25),
        Some(119_025)
    );
    assert_eq!(
        resolve_head_key(Some(112_009), None, None, 25),
        Some(112_000)
    );
    // Garment 19xxxx forces hair instead of equipped armet.
    assert_eq!(
        resolve_head_key(Some(111_009), Some(191_000), None, 25),
        Some(119_025)
    );
    // Garment 18xxxx and armor 137(20..=90) suppress both armet and hair.
    assert_eq!(
        resolve_head_key(Some(111_009), Some(181_000), None, 25),
        None
    );
    assert_eq!(
        resolve_head_key(Some(111_009), None, Some(137_020), 25),
        None
    );
    assert_eq!(
        resolve_head_key(Some(111_009), None, Some(137_090), 25),
        None
    );
    // No armet and hair == 0 yields None.
    assert_eq!(resolve_head_key(None, None, None, 0), None);
}

#[test]
fn a_refined_weapon_flashes_once_when_a_swing_starts() {
    use super::flashes::{Playing, load};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/Action3DEffect.ini").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut role = Character::load_preview(&mut assets, 1, 10).unwrap();
    let effects = crate::weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures = IdPathCatalog::parse(&assets.read("ini/3DTexture.ini").unwrap());
    let weapon = role.weapons[0].clone();
    let mut equip = |item| {
        let mut weapon = weapon.clone();
        weapon.item = item;
        load(&mut assets, &effects, &textures, &[weapon]).unwrap()
    };
    // Only quality 6 to 9 weapons have rows.
    assert!(equip(410_005).is_empty());
    assert!(
        equip(510_009)
            .iter()
            .any(|f| f.action == 300 && f.effect.is_none())
    );
    let flashes = equip(410_006);
    let swings: Vec<u32> = flashes.iter().map(|f| f.action).collect();
    assert_eq!(swings, [401, 402, 403]);
    let effect = flashes[0].effect.clone().unwrap();
    assert_eq!(effect.name, "Flash4101");
    // A weapon effect shares the model's scale and follows its socket.
    assert!(
        effect.meshes.is_empty()
            && effect.ribbons.iter().all(|p| {
                p.effect.as_ref().unwrap().projection_scale == crate::weapon_effects::MODEL_SCALE
                    && p.track == weapon.track
            })
    );
    role.flashes = flashes;

    let start = std::time::Instant::now();
    let at = |seconds: f32| start + std::time::Duration::from_secs_f32(seconds);
    let swing = |playing: &mut Playing, seconds, progress| {
        playing.update(&role, Action::Attack, Some(progress), 0., at(seconds))
    };
    let area = |trails: &[super::flashes::Layer]| -> f32 {
        trails
            .iter()
            .flat_map(|t| t.vertices.as_chunks::<3>().0)
            .map(|t| {
                let [a, b, c] = [t[0].0, t[1].0, t[2].0];
                ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() / 2.
            })
            .sum()
    };
    let mut playing = Playing::default();
    // Already swinging when first seen: nothing starts.
    assert!(swing(&mut playing, 0., 0.5).is_empty());
    playing.update(&role, Action::Idle, None, 0., at(0.));
    // The line has not moved yet, so the ribbon is there but empty.
    assert!(area(&swing(&mut playing, 0., 0.)) < 1.);
    let mut widest: f32 = 0.;
    for frame in 1..=20 {
        let trails = swing(&mut playing, frame as f32 / 60., frame as f32 / 20.);
        assert!(!trails.is_empty());
        widest = widest.max(area(&trails));
    }
    assert!(widest > 200., "swept {widest}");
    // A second swing keeps the running effect's clock.
    swing(&mut playing, 0.35, 0.);
    assert!(swing(&mut playing, effect.duration + 0.01, 0.5).is_empty());
    // Once it has played, the next swing starts it again.
    assert!(!swing(&mut playing, effect.duration + 0.02, 0.).is_empty());
    // Changing weapons drops the old weapon's effect.
    role.flashes = Vec::new();
    assert!(
        playing
            .update(
                &role,
                Action::Attack,
                Some(0.1),
                0.,
                at(effect.duration + 0.03)
            )
            .is_empty()
    );
}

#[test]
fn super_wand_clears_flash_on_combat_idle() {
    use super::flashes::{Playing, load};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/Action3DEffect.ini").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut role = Character::load_preview(&mut assets, 1, 10).unwrap();
    let effects = crate::weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures = IdPathCatalog::parse(&assets.read("ini/3DTexture.ini").unwrap());
    let mut weapon = role.weapons[0].clone();
    for wand in [561_239, 561_339] {
        weapon.item = wand;
        let flashes = load(&mut assets, &effects, &textures, &[weapon.clone()]).unwrap();
        assert!(
            flashes
                .iter()
                .any(|f| f.action == 401
                    && f.effect.as_ref().is_some_and(|e| e.name == "Flash56146")),
            "wand {wand} should load Flash56146 on Attack"
        );
        assert!(
            flashes
                .iter()
                .any(|f| f.action == 300 && f.effect.is_none()),
            "wand {wand} should clear flashes on CombatIdle"
        );
        role.flashes = flashes;
        let mut playing = Playing::default();
        let start = std::time::Instant::now();
        let at = |s: f32| start + std::time::Duration::from_secs_f32(s);
        playing.update(&role, Action::Idle, None, 0., at(0.0));
        assert!(
            !playing
                .update(&role, Action::Attack, Some(0.1), 0., at(0.05))
                .is_empty()
        );
        assert!(
            playing
                .update(&role, Action::CombatIdle, None, 0., at(0.3))
                .is_empty()
        );
        assert!(
            playing
                .update(&role, Action::Jump, Some(0.2), 0., at(0.4))
                .is_empty()
        );
    }
}

/// Every shipped action row loads, apart from the four whose model file holds
/// only a camera and so draws nothing.
#[test]
fn every_shipped_weapon_flash_loads_its_blade_line() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/Action3DEffect.ini").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let effects = crate::weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures = IdPathCatalog::parse(&assets.read("ini/3DTexture.ini").unwrap());
    let text = assets.read("ini/Action3DEffect.ini").unwrap();
    let names: std::collections::BTreeSet<String> = String::from_utf8_lossy(&text)
        .lines()
        .filter_map(|l| l.split_once('='))
        .map(|(_, name)| name.trim().to_owned())
        .filter(|name| name.starts_with("Flash"))
        .collect();
    assert!(names.len() > 100);
    let mut empty = Vec::new();
    for name in &names {
        match effects.named(&mut assets, name, 0, &textures) {
            Ok((parts, particles)) => {
                assert!(particles.is_empty(), "{name}");
                assert!(
                    parts.iter().any(|p| {
                        p.mesh.vertices.len() as u32 == p.local.as_ref().unwrap().bone_count * 2
                    }),
                    "{name}"
                );
            }
            Err(_) => empty.push(name.as_str()),
        }
    }
    assert_eq!(
        empty,
        ["Flash56029", "Flash56030", "Flash56035", "Flash56036"]
    );
}
