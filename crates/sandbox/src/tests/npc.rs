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
    let mat = Model::load(&mut assets, 40).unwrap();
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
    let catalog = SectionCatalog::parse(&assets.read("ini/npc.ini").unwrap());
    let mut checked = 0;
    for section in catalog.sections() {
        let fix_dir = section.first("FixDir").unwrap_or("0") != "0";
        let effect = section.first("Effect").unwrap_or("none");
        let asb = section.first("ASB").unwrap_or("5");
        let adb = section.first("ADB").unwrap_or("6");
        if (fix_dir || !effect.eq_ignore_ascii_case("none") || asb != "5" || adb != "6")
            && let Some(id) = section
                .name
                .strip_prefix("NpcType")
                .and_then(|s| s.parse::<u16>().ok())
            && let Ok(model) = Model::load(&mut assets, id)
        {
            assert_eq!(model.fix_dir, fix_dir);
            checked += 1;
            if checked >= 3 {
                break;
            }
        }
    }
    assert!(checked > 0);
}
