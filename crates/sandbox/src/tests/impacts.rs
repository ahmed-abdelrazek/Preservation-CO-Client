use super::*;

fn scene() -> Scene {
    Scene {
        local_identity: 1_000_001,
        weapon_effects: Some(std::sync::Arc::new(
            sandbox_data::weapon_effect::Catalog::parse(
                b"[000]\nHitEffect=fist\nHitSound=sound/fist.wav\nBlkEffect=miss\nBlkSound=sound/miss.wav\n\
                  [420]\nHitEffect=blade\nHitSound=sound/blade.wav\nBlkEffect=blade\nBlkSound=sound/blade.wav\n",
            ),
        )),
        hero_attacker: Attacker {
            lookface: 1003,
            right: 420_339,
            left: 0,
        },
        ..Default::default()
    }
}

fn blow(actor: u32, target: u32, kind: u16, value: u32) -> sandbox_net::combat::Event {
    sandbox_net::combat::Event::Interaction(sandbox_net::combat::Interaction {
        swing: Default::default(),
        server_swing: false,
        timestamp: 0,
        actor,
        target,
        position: [0, 0],
        kind,
        value,
        extra: 0,
        raw: vec![],
    })
}

#[test]
fn the_attackers_weapon_picks_the_clip_and_the_hero_target_has_none() {
    let mut scene = scene();
    let now = Instant::now();
    scene.events = vec![
        // The hero's sword on another player.
        (1, now, blow(1_000_001, 1_000_002, 2, 9)),
        // A blow on the hero, and an arrow: neither has a spark.
        (2, now, blow(400_001, 1_000_001, 2, 9)),
        (3, now, blow(1_000_001, 1_000_002, 25, 9)),
    ];
    scene.intake_impacts([10., 10.]);
    assert_eq!(scene.impacts.len(), 1);
    let impact = scene.impact((1, now)).unwrap();
    assert_eq!(impact.sound.as_deref(), Some("sound/blade.wav"));
    assert_eq!(impact.effect.as_deref(), Some("blade"));
    assert_eq!(impact.delay, DEFAULT_MS as f32 / 1000.);
    let mut visuals = Vec::new();
    scene.impact_visuals(&mut visuals);
    assert_eq!(visuals.len(), 1);
    assert_eq!(visuals[0].actor, 1_000_002);
    // Already consumed sequences are not replayed.
    scene.intake_impacts([10., 10.]);
    assert_eq!(scene.impacts.len(), 1);
}

#[test]
fn every_supplied_spark_loads_as_a_named_effect() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/WeaponEffect.ini").exists() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let effects = crate::weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures =
        sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3dtexture.ini").unwrap());
    let table =
        sandbox_data::weapon_effect::Catalog::parse(&assets.read("ini/WeaponEffect.ini").unwrap());
    let names: std::collections::BTreeSet<_> = table
        .records()
        .flat_map(|record| [&record.hit.effect, &record.blocked.effect])
        .flatten()
        .collect();
    assert!(!names.is_empty());
    for name in names {
        crate::character::CoolEffect::load(&mut assets, &effects, &textures, name.clone())
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
}
