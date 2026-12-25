use super::*;

#[test]
fn twin_city_standby_poses_repeat_at_the_recorded_cadence() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let catalog = Catalog::load(&mut assets).unwrap();
    // Approximate repeat lags in the 30 fps recording. The client uses
    // elapsed time, so sample the asset clock independently of redraws.
    for (appearance, facing, frames) in [(7, 7, 31), (28, 6, 21), (174, 6, 20)] {
        let model = catalog.model(&mut assets, appearance).unwrap();
        let period = frames as f32 * 0.033;
        let mut moving = false;
        assert!(!model.parts.is_empty());
        for part in &model.parts {
            assert_eq!(part.standby.frame_count, frames);
            let pose = |seconds| model.vertices(part, seconds, facing);
            let start = pose(0.0);
            assert!(!start.is_empty());
            for fraction in [0.125, 0.375, 0.625, 0.875] {
                let time = period * fraction;
                let sample = pose(time);
                let repeated = pose(time + period);
                for (((p, _), (q, _)), (origin, _)) in sample.iter().zip(&repeated).zip(&start) {
                    for axis in 0..3 {
                        assert!(
                            (p[axis] - q[axis]).abs() < 0.001,
                            "NPC {appearance} at {time}"
                        );
                        moving |= (p[axis] - origin[axis]).abs() > 0.1;
                    }
                }
            }
        }
        assert!(moving, "NPC {appearance} has a frozen pose");
    }
}

#[test]
fn server_profiles_fill_only_known_gaps_in_the_client_catalog() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut catalog = Catalog::load(&mut assets).unwrap();
    for (id, texture) in [
        (34, "9990212.dds"),
        (324, "9990113.dds"),
        (938, "9992650.dds"),
        (939, "9992650.dds"),
    ] {
        let model = catalog.model(&mut assets, id).unwrap();
        assert_eq!(model.parts.len(), 1);
        assert!(model.parts[0].texture.ends_with(texture));
        if id == 34 {
            // Each foot03 effect entry can expand to multiple mesh layers.
            for path in ["C3/Effect/foot03/1.dds", "C3/Effect/foot03/2.dds"] {
                assert!(
                    model
                        .effect_parts
                        .iter()
                        .any(|part| part.texture.eq_ignore_ascii_case(path))
                );
            }
        }
        // The NPC mesh is drawn at 75%, its `Effect=` at 100%.
        assert!(
            model
                .effect_parts
                .iter()
                .filter_map(|part| part.effect.as_ref())
                .chain(model.effect_particles.iter().map(|p| &p.timing))
                .all(|timing| timing.projection_scale == 1.)
        );
        assert_eq!((model.asb, model.adb, model.fix_dir), (5, 6, false));
        let vertices = model.vertices(&model.parts[0], 0.3, 6);
        assert!(!vertices.is_empty());
        assert!(
            vertices
                .iter()
                .all(|(p, _)| p.iter().all(|v| v.is_finite()))
        );
    }
    catalog.definitions = SectionCatalog::parse(b"[NpcType34]\nSimpleObjID=invalid\n");
    assert!(catalog.model(&mut assets, 34).is_err());
    catalog.definitions = SectionCatalog::parse(b"[NpcType324]\nSimpleObjID=invalid\n");
    assert!(catalog.model(&mut assets, 324).is_err());
    assert!(catalog.model(&mut assets, 6553).is_err());
}

#[test]
fn imported_confiscator_uses_local_art_and_preserves_the_baseline_name() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    if !root.join("compatibility/5721/npc873/npc.ini").is_file() {
        return;
    }
    let mut assets = Assets::open(&root.join("5065")).unwrap();
    let mut catalog = Catalog::load(&mut assets).unwrap();
    let model = catalog.model(&mut assets, 873).unwrap();
    assert_eq!(model.name, "ZhangChenjun");
    assert_eq!(model.parts.len(), 1);
    assert_eq!(
        model.parts[0].texture,
        "compatibility/5721/npc873/9990110.dds"
    );
    assert_eq!(
        assets.read(&model.parts[0].texture).unwrap(),
        assets.read("c3/texture/9990110.dds").unwrap()
    );
    assert_eq!(
        assets
            .read("compatibility/5721/npc873/9990110100.c3")
            .unwrap(),
        assets.read("c3/npc/9990110100.c3").unwrap()
    );
    assert!(assets.read("compatibility/5721/npc873/../npc.ini").is_err());
    let vertices = model.vertices(&model.parts[0], 0.3, 6);
    assert!(
        !vertices.is_empty()
            && vertices
                .iter()
                .all(|(p, _)| p.iter().all(|v| v.is_finite()))
    );
    catalog.definitions = SectionCatalog::parse(b"[NpcType873]\nSimpleObjID=invalid\n");
    assert!(catalog.model(&mut assets, 873).is_err());
}

fn npc(identity: u32, appearance: u16) -> NpcInfo {
    let mut raw = vec![0; 20];
    raw[..2].copy_from_slice(&20_u16.to_le_bytes());
    raw[2..4].copy_from_slice(&2030_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&identity.to_le_bytes());
    let mut npc = NpcInfo::decode(&raw).unwrap();
    npc.lookface = appearance * 10;
    npc
}

#[test]
fn ghostmaster_faces_the_contact_tile_until_replaced_or_removed() {
    let mut ghost = npc(968, 7);
    ghost.lookface = 76;
    ghost.kind = 29;
    ghost.x = 437;
    ghost.y = 444;
    let snapshot = |revision, npcs| Snapshot {
        revision,
        npcs,
        actors: vec![],
        events: vec![],
    };
    let mut scene = Scene::default();
    scene.replace(snapshot(1, vec![ghost.clone()]));
    scene.face_contact(968, [442, 447]);
    assert_eq!(scene.facing(&ghost, false), 7);
    assert_eq!(scene.facing(&ghost, true), 0);
    assert_eq!(scene.records[&968], ghost);
    scene.replace(snapshot(2, vec![ghost.clone(), npc(2001, 174)]));
    assert_eq!(scene.facing(&ghost, false), 7);
    scene.face_contact(968, [443, 443]);
    assert_eq!(scene.facing(&ghost, false), 6);
    scene.face_contact(968, [437, 444]);
    assert_eq!(scene.facing(&ghost, false), 4);
    ghost.lookface = 75;
    scene.replace(snapshot(3, vec![ghost.clone()]));
    assert_eq!(scene.facing(&ghost, false), 5);
    scene.face_contact(968, [442, 447]);
    scene.replace(snapshot(4, vec![]));
    scene.replace(snapshot(5, vec![ghost.clone()]));
    assert_eq!(scene.facing(&ghost, false), 5);
    scene.face_contact(968, [442, 447]);
    scene.reset_for_map_transfer();
    assert!(scene.contact_facing.is_empty());
}

#[test]
fn excluded_contacts_and_missing_targets_do_not_turn() {
    let mut scene = Scene::default();
    scene.face_contact(99, [1, 1]);
    for kind in [9, 10, 14, 21, 22, 23] {
        let mut target = npc(1, 7);
        target.kind = kind;
        scene.records.insert(1, target);
        scene.face_contact(1, [1, 1]);
    }
    assert!(scene.contact_facing.is_empty());
}

#[test]
fn market_mat_loads_with_a_visible_footprint() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mat = Catalog::load(&mut assets)
        .unwrap()
        .model(&mut assets, 40)
        .unwrap();
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for part in &mat.parts {
        for (p, _) in mat.vertices(part, 0., 6) {
            for i in 0..2 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
    }
    eprintln!("Mat bounds {min:?}..{max:?}");
    assert!(max[0] - min[0] > 32. && max[1] - min[1] > 12.);
}

#[test]
fn furniture_does_not_pin_unrelated_npc_appearance() {
    let mut scene = Scene::default();
    scene.failed.extend(0..256);
    let mut table = npc(1, 7);
    table.kind = 25;
    scene.records.insert(1, table);
    scene.evict_unneeded();
    assert!(scene.failed.is_empty());
}
#[test]
fn full_cache_frees_appearances_no_visible_npc_uses() {
    let mut scene = Scene::default();
    scene.failed.extend(0..256);
    scene.records.insert(1, npc(1, 7));
    scene.records.insert(2, npc(2, 300));
    scene.evict_unneeded();
    assert_eq!(scene.failed, HashSet::from([7]));
    // Below the cap nothing is evicted, so remembered failures stay quiet.
    scene.failed.extend([9, 10]);
    scene.evict_unneeded();
    assert_eq!(scene.failed.len(), 3);
}

#[test]
fn twin_city_merchants_and_ghostmaster_load_in_all_directions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let catalog = Catalog::load(&mut assets).unwrap();
    for id in [1, 2, 7, 605, 992, 993] {
        let model = catalog.model(&mut assets, id).unwrap();
        assert!(!model.parts.is_empty(), "NPC {id}");
        for part in &model.parts {
            assets.image(&part.texture).unwrap();
            for dir in 0..8 {
                for seconds in [0., 0.375, 1.25] {
                    let vertices = model.vertices(part, seconds, dir);
                    assert!(!vertices.is_empty(), "NPC {id}");
                    assert!(
                        vertices
                            .iter()
                            .all(|(p, uv)| p.iter().chain(uv).all(|v| v.is_finite())),
                        "NPC {id}"
                    );
                }
            }
        }
    }
}

#[test]
fn blend_from_d3d_and_npc_fixdir_effect_profiles_load() {
    use crate::weapon_effects::Blend;
    assert_eq!(Blend::from_d3d(5, 6), Blend::Alpha);
    assert_eq!(Blend::from_d3d(5, 2), Blend::Additive);
    assert_eq!(Blend::from_d3d(3, 7), Blend::ColorAdditive);
    assert_eq!(Blend::from_d3d(9, 2), Blend::DestAdditive);
    assert_eq!(Blend::from_d3d(5, 9), Blend::AlphaDest);
    assert_eq!(Blend::from_d3d(8, 4), Blend::InvDestInvSrc);

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let catalog = Catalog::load(&mut assets).unwrap();
    let mut checked = 0;
    let mut blend_counts = [0; BLENDS.len()];
    let mut failures = vec![];
    for section in catalog.definitions.sections() {
        let fix_dir = section.first("FixDir").unwrap_or("0") != "0";
        let effect = section.first("Effect").unwrap_or("none");
        let asb = section.first("ASB").unwrap_or("5");
        let adb = section.first("ADB").unwrap_or("6");
        if (fix_dir || !effect.eq_ignore_ascii_case("none") || asb != "5" || adb != "6")
            && let Some(id) = section
                .name
                .get(.."NpcType".len())
                .filter(|s| s.eq_ignore_ascii_case("NpcType"))
                .and_then(|_| section.name["NpcType".len()..].parse::<u16>().ok())
        {
            let model = match catalog.model(&mut assets, id) {
                Ok(m) => m,
                Err(e) => {
                    failures.push(format!("{id}: {e}"));
                    continue;
                }
            };
            assert_eq!(model.fix_dir, fix_dir);
            if (model.asb, model.adb) != (5, 6) {
                let Blend::Npc(index) = model.blend() else {
                    panic!("Unhandled NPC blend for {id}")
                };
                blend_counts[index] += 1;
            }
            assert_eq!(
                (model.asb, model.adb),
                (asb.parse().unwrap(), adb.parse().unwrap())
            );
            if !effect.eq_ignore_ascii_case("none")
                && model.effect_parts.is_empty()
                && model.effect_particles.is_empty()
            {
                failures.push(format!("{id}: missing {effect}"));
            }
            for part in &model.parts {
                for (seconds, dir) in [(0., 0), (0.375, 3), (1.25, 7)] {
                    let vertices = model.vertices(part, seconds, dir);
                    assert!(
                        vertices
                            .iter()
                            .all(|(p, uv)| p.iter().chain(uv).all(|v| v.is_finite())),
                        "NPC {id}"
                    );
                    if fix_dir {
                        assert_eq!(vertices, model.vertices(part, seconds, 0));
                    }
                }
            }
            checked += 1;
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
    assert_eq!(checked, 83);
    assert_eq!(blend_counts, [4, 8, 1, 8, 10, 1]);
    eprintln!("Checked {checked} special NPC profiles");
}

#[test]
fn pedlar_loads_standby_rest_and_blaze_and_transitions_on_hit() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let catalog = Catalog::load(&mut assets).unwrap();
    let model = catalog.model(&mut assets, 270).unwrap();
    assert!(model.has_motion(MotionKind::StandBy));
    assert!(model.has_motion(MotionKind::Rest));
    assert!(model.has_motion(MotionKind::Blaze));
    let standby = model.vertices_for(&model.parts[0], MotionKind::StandBy, 0.0, 0);
    let blaze = model.vertices_for(&model.parts[0], MotionKind::Blaze, 0.3, 0);
    assert_ne!(standby, blaze);

    let mut scene = Scene::default();
    let pedlar = npc(999, 270);
    scene.records.insert(999, pedlar);
    scene.models.insert(270, model);

    scene.advance_motions(1.0);
    assert_eq!(scene.motion(999, 1.0).0, MotionKind::StandBy);

    scene.note_hit(999);
    scene.advance_motions(1.1);
    assert_eq!(scene.motion(999, 1.1).0, MotionKind::Blaze);

    // Within 20s cooldown, another hit does not re-trigger Blaze after Blaze ends.
    let blaze_dur = scene.models[&270].motion_duration(MotionKind::Blaze);
    let after_blaze = 1.1 + blaze_dur + 0.05;
    scene.advance_motions(after_blaze);
    assert_eq!(scene.motion(999, after_blaze).0, MotionKind::StandBy);

    scene.note_hit(999);
    scene.advance_motions(after_blaze + 0.05);
    assert_eq!(scene.motion(999, after_blaze + 0.05).0, MotionKind::StandBy);

    // After 20s cooldown, note_hit triggers Blaze again.
    scene.note_hit(999);
    scene.advance_motions(21.2);
    assert_eq!(scene.motion(999, 21.2).0, MotionKind::Blaze);
}
