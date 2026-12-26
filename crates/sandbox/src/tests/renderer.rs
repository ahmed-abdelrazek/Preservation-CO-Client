use super::{
    BatchKey, Draw, DrawBatch, PipelineKey, WorldObject, order_world_objects, plan_batches, quad,
    textures::{TextureId, TextureStore},
};
use crate::weapon_effects::Blend;

#[test]
fn bless_caster_uses_direct_additive_weights_only_for_its_five_textures() {
    use super::resources::texture_format;
    use wgpu::TextureFormat::{Rgba8Unorm, Rgba8UnormSrgb};
    for index in 1..=5 {
        assert_eq!(
            texture_format(&format!("c3/effect/luckdiffuse/{index}.DDS")),
            Rgba8Unorm
        );
    }
    for path in [
        "c3/effect/LuckDiffuse/6.dds",
        "c3/effect/LuckDiffuse/10.dds",
        "c3/effect/LuckDiffuse/é.dds",
        "c3/effect/LuckAbsorb/1.dds",
        "c3/effect/bless/1.dds",
        "@label",
    ] {
        assert_eq!(texture_format(path), Rgba8UnormSrgb);
    }
}

#[test]
fn installed_bless_layers_use_the_caster_texture_profile() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/3DEffect.ini").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let catalog = crate::weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures =
        sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3DTexture.ini").unwrap());
    let effect =
        crate::character::CoolEffect::load(&mut assets, &catalog, &textures, "LuckDiffuse".into())
            .unwrap();
    assert_eq!((effect.parts.len(), effect.particles.len()), (6, 12));
    let paths = effect
        .parts
        .iter()
        .map(|p| &p.texture)
        .chain(effect.particles.iter().map(|p| &p.texture))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(paths.len(), 5);
    for path in paths {
        assert_eq!(
            super::resources::texture_format(path),
            wgpu::TextureFormat::Rgba8Unorm,
            "{path}"
        );
        let image = assets.image(path).unwrap();
        assert!(
            image
                .pixels()
                .any(|p| p[3] > 0 && p.0[..3].iter().any(|v| (1..128).contains(v)))
        );
    }
}

#[test]
fn creature_nameplates_keep_sharp_health_bars_when_magnified() {
    use super::resources::use_nearest_sampler;
    for key in [
        "@actor-label/415153",
        "@actor-label/999999",
        "@label",
        "@label-hover",
        "@build",
        "@ground-name/42",
        "data/MapItemIcon/1000000.dds",
        "data/map/puzzle/tile.dds",
    ] {
        assert!(use_nearest_sampler(key), "{key}");
    }
    for key in [
        "@actor-label/1000000",
        "@actor-label/",
        "@actor-label/12x",
        "@npc-label/415153",
        "c3/texture/001.dds",
    ] {
        assert!(!use_nearest_sampler(key), "{key}");
    }
}

fn dummy_object(texture: usize, tile: [f32; 2], base: [f32; 2], scene_part: bool) -> WorldObject {
    WorldObject {
        tile,
        base,
        scene_part,
        draws: vec![Draw {
            texture: TextureId(texture),
            vertices: 0..0,
            depth_test: false,
            depth_write: false,
            depth_group: 0,
            scissor: None,
            blend: Blend::Alpha,
        }],
        children: Vec::new(),
    }
}

#[test]
fn shared_samples_expire_on_the_next_draw_and_overflow_is_rendered() {
    let mut samples = super::FrameSamples::new();
    samples.remaining = 3;
    let read = |v: &[i32]| v.len();
    assert_eq!(samples.sample((7, 0), || vec![1, 2], read), [1, 2]);
    assert_eq!(
        samples.sample((7, 0), || panic!("duplicate pose"), read),
        [1, 2]
    );
    assert_eq!(samples.sample((7, 1), || vec![3, 4], read), [3, 4]);
    assert_eq!(samples.sample((7, 1), || vec![5, 6], read), [5, 6]);
    assert_eq!(
        samples.sample((7, 0), || panic!("evicted pose"), read),
        [1, 2]
    );
    assert_eq!(samples.remaining, 1);
    let mut next = super::FrameSamples::new();
    assert_eq!(next.sample((7, 0), || vec![7, 8], read), [7, 8]);
}

#[test]
fn scene_part_bridge_renders_before_actors_in_its_footprint() {
    let ordered = order_world_objects(vec![
        dummy_object(0, [170.0, 549.0], [7.0, 9.0], true),
        dummy_object(1, [167.0, 545.0], [1.0, 1.0], false),
        dummy_object(2, [168.0, 546.0], [1.0, 1.0], false),
    ]);
    assert_eq!(ordered.len(), 1);
    assert_eq!(ordered[0].draws[0].texture, TextureId(0));
    let children: Vec<_> = ordered[0]
        .children
        .iter()
        .map(|c| c.draws[0].texture)
        .collect();
    assert_eq!(children, [TextureId(1), TextureId(2)]);
}

#[test]
fn bridge_seam_keeps_the_crowd_with_the_deck_under_their_feet() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let map = crate::map::Map::load(&mut assets, 1002).unwrap();
    let deck = |id, x| {
        let sprite = map
            .sprites
            .iter()
            .find(|s| s.scene_part && s.tile == [x, 548.])
            .unwrap();
        assert!(sprite.frame(0., 0).ends_with("bridge06.msk"));
        dummy_object(id, sprite.tile, sprite.base, true)
    };
    let mut objects = vec![deck(1, 159.), deck(0, 152.)];
    for id in 2..66 {
        let x = if id % 2 == 0 { 152.49 } else { 152.5 };
        objects.push(dummy_object(id, [x, 545.], [1., 1.], false));
    }
    let ordered = order_world_objects(objects);
    assert_eq!(ordered.len(), 2);
    for (i, part) in ordered.iter().enumerate() {
        assert_eq!(part.draws[0].texture, TextureId(i));
        let children: Vec<_> = part.children.iter().map(|c| c.draws[0].texture).collect();
        assert_eq!(
            children,
            (2 + i..66).step_by(2).map(TextureId).collect::<Vec<_>>()
        );
    }
}

#[test]
fn bridge_child_insertion_stops_at_the_first_covering_child() {
    let ordered = order_world_objects(vec![
        dummy_object(0, [12., 12.], [5., 5.], true),
        dummy_object(1, [10., 10.], [1., 1.], false),
        dummy_object(2, [8., 12.], [1., 1.], false),
        dummy_object(3, [9., 11.], [2., 1.], false),
    ]);
    // All three share a depth sum. Only the last two overlap in X.
    let children: Vec<_> = ordered[0]
        .children
        .iter()
        .map(|c| c.draws[0].texture)
        .collect();
    assert_eq!(children, [1, 3, 2].map(TextureId));
}

#[test]
fn crowded_tile_preserves_draw_order_between_rear_and_front_rows() {
    let mut objects: Vec<_> = (1..129)
        .map(|id| dummy_object(id, [435., 443.], [1., 1.], false))
        .collect();
    objects.push(dummy_object(129, [435., 444.], [1., 1.], false));
    objects.push(dummy_object(0, [435., 442.], [1., 1.], false));
    let ordered = order_world_objects(objects);
    assert_eq!(ordered.len(), 130);
    for (i, object) in ordered.iter().enumerate() {
        assert_eq!(object.draws[0].texture, TextureId(i));
    }
}

#[test]
fn overlapping_terrain_attaches_once_to_first_matching_part() {
    let ordered = order_world_objects(vec![
        dummy_object(1, [11., 11.], [3., 3.], true),
        dummy_object(0, [10., 10.], [3., 3.], true),
        dummy_object(2, [10., 10.], [1., 1.], false),
    ]);
    assert_eq!(ordered.len(), 2);
    assert_eq!(ordered[0].children.len(), 1);
    assert_eq!(ordered[0].children[0].draws[0].texture, TextureId(2));
    assert!(ordered[1].children.is_empty());
}

#[test]
fn twin_city_guard_crosses_behind_ghostmaster_in_front_of_the_noticeboard() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let map = crate::map::Map::load(&mut assets, 1002).unwrap();
    let board = map
        .sprites
        .iter()
        .find(|s| s.tile == [435., 446.] && s.frame(0., 0).ends_with("capital54.dds"))
        .expect("Twin City noticeboard");
    assert_eq!(board.base, [2., 5.]);
    assert!(!board.scene_part);

    // Recording 205800, fixed camera before the jump. The guard's cells
    // are inferred from his feet, not from a captured movement packet.
    let center = map.project([443., 443.]);
    let screen = |tile| {
        let [x, y] = map.project(tile);
        [x - center[0] + 513., y - center[1] + 464.]
    };
    let ghostmaster = [437., 444.];
    assert_eq!(screen(ghostmaster), [289., 384.]);
    for (guard, feet, expected) in [
        ([437., 446.], [225., 416.], [0, 1, 2]),
        ([436., 444.], [257., 368.], [0, 2, 1]),
    ] {
        assert_eq!(screen(guard), feet);
        let ordered = order_world_objects(vec![
            dummy_object(0, board.tile, board.base, board.scene_part),
            dummy_object(1, ghostmaster, [1., 1.], false),
            dummy_object(2, guard, [1., 1.], false),
        ]);
        let layers: Vec<_> = ordered.iter().map(|o| o.draws[0].texture).collect();
        assert_eq!(layers, expected.map(TextureId));
    }
}

#[test]
fn twin_city_arch_masks_the_player_and_weapons_together() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let map = crate::map::Map::load(&mut assets, 1002).unwrap();
    let gate: Vec<_> = map
        .sprites
        .iter()
        .filter(|s| (430.0..=448.0).contains(&s.tile[0]) && (410.0..=432.0).contains(&s.tile[1]))
        .map(|s| (s, assets.image(s.frame(0., 0)).unwrap()))
        .collect();
    // 014523 at 9.2–9.9 s. Sample the cover in front of the hero's
    // draw group at offsets from the projected ground, including both
    // sides of the arch opening. The name belongs to a later overlay.
    for (y, dy, left, right, expected) in [
        (419., -96, -48, 16, [Some("ct080.dds"), Some("ct080.dds")]),
        (421., -144, -48, 16, [Some("ct085.dds"), None]),
        (423., -64, -56, 0, [None, Some("ct084.dds")]),
        (425., -80, 0, 56, [None, Some("ct084.dds")]),
        (427., -80, 0, 56, [None, None]),
    ] {
        let tile = [439., y];
        let ground = map.project(tile);
        let mut objects: Vec<_> = gate
            .iter()
            .enumerate()
            .map(|(id, (s, _))| dummy_object(id, s.tile, s.base, s.scene_part))
            .collect();
        let hero = TextureId(gate.len());
        objects.push(dummy_object(hero.0, tile, [1., 1.], false));
        let layers = order_world_objects(objects);
        let index = layers
            .iter()
            .position(|o| o.draws[0].texture == hero)
            .unwrap();
        let cover = |dx: i32| {
            layers[index + 1..].iter().rev().find_map(|o| {
                let (s, image) = &gate[o.draws[0].texture.0];
                let x = (ground[0] - s.origin[0]) as i32 + dx;
                let y = (ground[1] - s.origin[1]) as i32 + dy;
                let pixel = image.get_pixel_checked(x as u32, y as u32)?;
                (pixel[3] > 128).then(|| s.frame(0., 0).rsplit('/').next().unwrap())
            })
        };
        assert_eq!(
            [cover(left), cover(right)],
            expected,
            "ground tile {tile:?}"
        );
    }
}

#[test]
fn noticeboard_occludes_until_the_actor_crosses_the_cell_boundary() {
    for (x, expected) in [(435.49, [1, 0]), (435.5, [0, 1])] {
        let ordered = order_world_objects(vec![
            dummy_object(0, [435., 446.], [2., 5.], false),
            dummy_object(1, [x, 443.], [1., 1.], false),
        ]);
        assert_eq!(
            ordered
                .iter()
                .map(|o| o.draws[0].texture)
                .collect::<Vec<_>>(),
            expected.map(TextureId)
        );
    }
}

#[test]
fn non_scene_cover_object_still_occludes_actor_behind_it() {
    let ordered = order_world_objects(vec![
        dummy_object(0, [435.0, 446.0], [2.0, 5.0], false),
        dummy_object(1, [434.0, 441.0], [1.0, 1.0], false),
        dummy_object(2, [436.0, 443.0], [1.0, 1.0], false),
    ]);
    let names: Vec<_> = ordered.iter().map(|o| o.draws[0].texture).collect();
    assert_eq!(names, [TextureId(1), TextureId(0), TextureId(2)]);
}

#[test]
fn sprite_quad_keeps_its_winding_and_uvs() {
    let vertices = quad([0.0, 0.0], [100.0, 50.0], [200.0, 100.0]);
    assert_eq!(vertices.len(), 6);
    assert_eq!(
        vertices.iter().map(|v| v.position).collect::<Vec<_>>(),
        [
            [-1.0, 1.0, 0.9],
            [0.0, 1.0, 0.9],
            [0.0, 0.0, 0.9],
            [-1.0, 1.0, 0.9],
            [0.0, 0.0, 0.9],
            [-1.0, 0.0, 0.9],
        ]
    );
    assert_eq!(
        vertices.iter().map(|v| v.uv).collect::<Vec<_>>(),
        [
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
        ]
    );
}

#[test]
fn texture_store_interns_recycles_and_trims_slots() {
    let mut store = TextureStore::new();
    let a = store.insert("map/a.dds", 10u32);
    let b = store.insert("map/b.dds", 20u32);
    let hud = store.insert("@hud", 99u32);
    assert_eq!(store.len(), 3);
    assert_eq!(store.id("map/a.dds"), Some(a));
    assert_eq!(store.get(b), Some(&20));
    assert_eq!(store.name(hud), Some("@hud"));

    // Updating an existing key reuses its TextureId.
    assert_eq!(store.insert("map/a.dds", 11u32), a);
    assert_eq!(store.get(a), Some(&11));

    // Removing and retaining frees slots and recycles them on the next insert.
    assert_eq!(store.remove("map/b.dds"), Some(20));
    assert_eq!(store.id("map/b.dds"), None);
    let c = store.insert("map/c.dds", 30u32);
    assert_eq!(c, b);

    store.retain(|name, _| name.starts_with('@'));
    assert_eq!(store.len(), 1);
    assert!(store.contains("@hud"));
    assert!(!store.contains("map/a.dds"));
    assert!(!store.contains("map/c.dds"));
}

#[test]
fn plan_batches_merges_adjacent_compatible_draws_without_reordering() {
    let mk = |texture, depth_test, depth_write, blend, scissor| Draw {
        texture: TextureId(texture),
        vertices: 0..0,
        depth_test,
        depth_write,
        depth_group: 0,
        scissor,
        blend,
    };
    let draws = vec![
        mk(1, false, false, Blend::Alpha, None),
        mk(1, false, false, Blend::Alpha, None),
        mk(2, false, false, Blend::Alpha, None),
        mk(2, false, false, Blend::Additive, None),
        mk(2, false, false, Blend::Additive, Some([10, 10, 50, 50])),
        mk(1, false, false, Blend::Alpha, None),
    ];
    let ranges = vec![0..6, 6..12, 12..18, 18..24, 24..30, 30..36];
    let full = [0, 0, 1024, 768];
    let batches = plan_batches(&draws, &ranges, full);
    assert_eq!(
        batches,
        vec![
            DrawBatch {
                key: BatchKey {
                    pipeline: PipelineKey::Sprites,
                    texture: TextureId(1),
                    scissor: full,
                },
                vertices: 0..12,
            },
            DrawBatch {
                key: BatchKey {
                    pipeline: PipelineKey::Sprites,
                    texture: TextureId(2),
                    scissor: full,
                },
                vertices: 12..18,
            },
            DrawBatch {
                key: BatchKey {
                    pipeline: PipelineKey::SpritesAdditive,
                    texture: TextureId(2),
                    scissor: full,
                },
                vertices: 18..24,
            },
            DrawBatch {
                key: BatchKey {
                    pipeline: PipelineKey::SpritesAdditive,
                    texture: TextureId(2),
                    scissor: [10, 10, 50, 50],
                },
                vertices: 24..30,
            },
            DrawBatch {
                key: BatchKey {
                    pipeline: PipelineKey::Sprites,
                    texture: TextureId(1),
                    scissor: full,
                },
                vertices: 30..36,
            },
        ]
    );
}

#[test]
fn depth_passes_prevent_batching_across_actor_depth_groups() {
    let mk_actor = |depth_group| Draw {
        texture: TextureId(7),
        vertices: 0..0,
        depth_test: true,
        depth_write: true,
        depth_group,
        scissor: None,
        blend: Blend::Alpha,
    };
    let draws = [mk_actor(101), mk_actor(202)];
    let ranges = [0..12, 12..24];
    let passes = super::depth_passes(draws.iter().map(|d| d.depth_test.then_some(d.depth_group)));
    assert_eq!(passes, vec![0..1, 1..2]);
    let full = [0, 0, 1024, 768];
    let per_pass: Vec<Vec<DrawBatch>> = passes
        .into_iter()
        .map(|group| plan_batches(&draws[group.clone()], &ranges[group], full))
        .collect();
    assert_eq!(per_pass.len(), 2);
    assert_eq!(per_pass[0][0].vertices, 0..12);
    assert_eq!(per_pass[1][0].vertices, 12..24);
}

#[test]
fn should_periodic_trim_enforces_age_interval_and_byte_budget() {
    let over = 200 * 1024 * 1024;
    let under = 64 * 1024 * 1024;
    assert!(!super::resources::should_periodic_trim(1800, over));
    assert!(!super::resources::should_periodic_trim(1801, over));
    assert!(!super::resources::should_periodic_trim(2100, under));
    assert!(super::resources::should_periodic_trim(2100, over));
}

#[test]
fn weather_textures_are_not_pinned_against_trim() {
    assert!(super::resources::is_pinned_texture("@hud"));
    assert!(super::resources::is_pinned_texture("@label"));
    assert!(super::resources::is_pinned_texture("@actor-label/1"));
    assert!(!super::resources::is_pinned_texture("@weather/ff0000"));
    assert!(!super::resources::is_pinned_texture(
        "@weather/ff0000/data/ripple.dds"
    ));
    assert!(!super::resources::is_pinned_texture("data/map/tile.dds"));
}

#[test]
fn sort_ground_tiles_groups_tiles_without_reordering_parallax_or_carpets() {
    let mk = |texture| Draw {
        texture: TextureId(texture),
        vertices: 0..0,
        depth_test: false,
        depth_write: false,
        depth_group: 0,
        scissor: None,
        blend: Blend::Alpha,
    };
    let mut ground_draws = [
        mk(9), // parallax prefix
        mk(3),
        mk(1),
        mk(3),
        mk(2),
        mk(1),
        mk(8), // floor-NPC carpet suffix
    ];
    let tile_end = ground_draws.len() - 1;
    super::sort_ground_tiles(&mut ground_draws[1..tile_end]);
    let order: Vec<usize> = ground_draws.iter().map(|d| d.texture.0).collect();
    assert_eq!(order, [9, 1, 1, 2, 3, 3, 8]);
}

#[test]
fn push_quad_into_appends_contiguously_in_shared_arena() {
    let mut arena = Vec::new();
    let first = super::push_quad_into(&mut arena, [0.0, 0.0], [10.0, 10.0], [200.0, 100.0]);
    let second = super::push_quad_into(&mut arena, [20.0, 20.0], [10.0, 10.0], [200.0, 100.0]);
    assert_eq!(first, 0..6);
    assert_eq!(second, 6..12);
    assert_eq!(arena.len(), 12);
}

#[test]
fn plan_depth_passes_packs_crowded_actors_into_one_pass_and_splits_above_limit() {
    let mut crowded = vec![None, None];
    for id in 1..=72u64 {
        crowded.push(Some(id));
        crowded.push(Some(id));
        crowded.push(None);
    }
    let plans = super::plan_depth_passes(crowded.into_iter(), super::MAX_DEPTH_SLICES_PER_PASS);
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].slice_count, 72);
    assert_eq!(plans[0].slices.len(), 72);
    assert_eq!(plans[0].slices[0].1, 0);
    assert_eq!(plans[0].slices[71].1, 71);

    // Repeating the same depth_group across an interleaved None keeps the same ordinal.
    let repeated = [Some(10), None, Some(10), Some(20)];
    let rep_plans = super::plan_depth_passes(repeated.into_iter(), 128);
    assert_eq!(rep_plans.len(), 1);
    assert_eq!(rep_plans[0].slice_count, 2);
    assert_eq!(rep_plans[0].slices, vec![(0..1, 0), (2..3, 0), (3..4, 1)]);

    // 130 distinct groups splits into 128 + 2 passes.
    let overflow: Vec<_> = (1..=130u64).map(Some).collect();
    let split = super::plan_depth_passes(overflow.into_iter(), 128);
    assert_eq!(split.len(), 2);
    assert_eq!(split[0].draws, 0..128);
    assert_eq!(split[0].slice_count, 128);
    assert_eq!(split[1].draws, 128..130);
    assert_eq!(split[1].slice_count, 2);
}

#[test]
fn remap_slice_z_preserves_intra_group_order_and_strict_painter_separation() {
    let count = super::MAX_DEPTH_SLICES_PER_PASS;
    for g in 0..count {
        let front = super::remap_slice_z(0.0, g, count);
        let back = super::remap_slice_z(1.0, g, count);
        assert!(front > 0.0 && back < 1.0 && front < back);
        if g + 1 < count {
            // Later painter group (g + 1) must lie strictly in front of earlier group (g).
            let next_back = super::remap_slice_z(1.0, g + 1, count);
            assert!(next_back < front, "group {} overlapped group {}", g + 1, g);
        }
    }
    // Shadow triangles at up to 16384 steps remain strictly ordered in the backmost slice.
    let mut prev = -1.0_f32;
    for i in 0..16_384 {
        let z = super::remap_slice_z(i as f32 / 16_384.0, 0, count);
        assert!(z > prev, "shadow z collapsed at {i}: {z} <= {prev}");
        prev = z;
    }
}
