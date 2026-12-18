use super::{Draw, WorldObject, order_world_objects, quad};
use crate::weapon_effects::Blend;

fn dummy_object(texture: &str, tile: [f32; 2], base: [f32; 2], scene_part: bool) -> WorldObject {
    WorldObject {
        tile,
        base,
        scene_part,
        draws: vec![Draw {
            texture: texture.to_owned(),
            vertices: Vec::new(),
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
        dummy_object("bridge", [170.0, 549.0], [7.0, 9.0], true),
        dummy_object("hero", [167.0, 545.0], [1.0, 1.0], false),
        dummy_object("npc", [168.0, 546.0], [1.0, 1.0], false),
    ]);
    assert_eq!(ordered.len(), 1);
    assert_eq!(ordered[0].draws[0].texture, "bridge");
    let children: Vec<_> = ordered[0]
        .children
        .iter()
        .map(|c| c.draws[0].texture.as_str())
        .collect();
    assert_eq!(children, ["hero", "npc"]);
}

#[test]
fn non_scene_cover_object_still_occludes_actor_behind_it() {
    let ordered = order_world_objects(vec![
        dummy_object("noticeboard", [435.0, 446.0], [2.0, 5.0], false),
        dummy_object("rear", [434.0, 441.0], [1.0, 1.0], false),
        dummy_object("ghostmaster", [436.0, 443.0], [1.0, 1.0], false),
    ]);
    let names: Vec<_> = ordered
        .iter()
        .map(|o| o.draws[0].texture.as_str())
        .collect();
    assert_eq!(names, ["rear", "noticeboard", "ghostmaster"]);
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
