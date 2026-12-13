use super::*;

fn test_tracker() -> Tracker {
    let ini = b"1002 4 348 209 160 225 TwinCity TwinCity 0 0 0 0 none\n\
                    1002 5 0 0 0 0 CentralPlain WindPlain 0 0 0 0 none\n\
                    1015 5 0 0 0 0 ReedIsland ReedIsland 0 0 0 0 none\n";
    Tracker::from_catalog(Catalog::parse(ini))
}

#[test]
fn map_entry_triggers_type5_and_subregion_requires_3s_dwell_with_cooldown() {
    let mut t = test_tracker();
    let t0 = Instant::now();

    // Spawning outside TwinCity sub-region immediately triggers WindPlain.
    assert_eq!(t.update(1002, [444, 453], t0).as_deref(), Some("WindPlain"));
    assert_eq!(t.current_name(), Some("CentralPlain"));
    assert_eq!(t.active_banner(), Some(("WindPlain", t0)));

    // Stepping into TwinCity gate starts 3s dwell.
    let t1 = t0 + Duration::from_secs(1);
    assert_eq!(t.update(1002, [438, 421], t1), None);
    assert_eq!(t.current_name(), Some("CentralPlain"));

    let t2 = t1 + Duration::from_millis(2999);
    assert_eq!(t.update(1002, [438, 421], t2), None);

    let t3 = t1 + Duration::from_secs(3);
    assert_eq!(t.update(1002, [438, 421], t3).as_deref(), Some("TwinCity"));
    assert_eq!(t.current_name(), Some("TwinCity"));
    assert_eq!(t.active_banner(), Some(("TwinCity", t3)));

    // Leaving TwinCity reverts after 3s dwell outside.
    let t4 = t3 + Duration::from_secs(1);
    assert_eq!(t.update(1002, [444, 453], t4), None);
    assert_eq!(t.current_name(), Some("TwinCity"));

    let t5 = t4 + Duration::from_secs(3);
    assert_eq!(t.update(1002, [444, 453], t5), None);
    assert_eq!(t.current_name(), Some("CentralPlain"));

    // Re-entering within 10-minute cooldown does not re-trigger TwinCity banner.
    let t6 = t5 + Duration::from_secs(10);
    assert_eq!(t.update(1002, [438, 421], t6), None);
    assert_eq!(
        t.update(1002, [438, 421], t6 + Duration::from_secs(4)),
        None
    );

    // Switching to Bird Island (1015) triggers ReedIsland immediately.
    let t7 = t6 + Duration::from_secs(5);
    assert_eq!(
        t.update(1015, [909, 681], t7).as_deref(),
        Some("ReedIsland")
    );
    assert_eq!(t.current_name(), Some("ReedIsland"));
}

#[test]
fn loads_supplied_5065_region_and_autorun_3d_effects() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let mut assets = crate::assets::Assets::open(&root).expect("5065 assets");
    let catalog = crate::weapon_effects::Catalog::load(&mut assets).expect("3DEffect catalog");
    let textures = sandbox_data::ini::IdPathCatalog::parse(
        &assets.read("ini/3dtexture.ini").expect("3dtexture.ini"),
    );
    for name in [
        "TwinCity",
        "ReedIsland",
        "WindPlain",
        "autorun",
        "autorun_end",
    ] {
        let effect =
            crate::character::CoolEffect::load(&mut assets, &catalog, &textures, name.to_owned())
                .unwrap_or_else(|e| panic!("failed to load {name}: {e}"));
        let batches = crate::world_effects::Model::sample_oriented(
            &effect.parts,
            &effect.particles,
            effect.duration * 0.5,
            false,
            0.0,
        );
        assert!(!batches.is_empty(), "{name} should produce draw batches");
        for batch in &batches {
            for (p, uv, opacity) in &batch.vertices {
                assert!(
                    p.iter()
                        .chain(uv)
                        .chain(std::iter::once(opacity))
                        .all(|v| v.is_finite()),
                    "{name} produced non-finite vertex"
                );
            }
        }
    }
}
