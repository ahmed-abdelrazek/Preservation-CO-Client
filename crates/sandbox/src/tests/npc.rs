use super::*;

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
