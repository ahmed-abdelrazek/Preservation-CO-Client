use super::*;

#[test]
fn twin_city_jumps_match_recorded_shoe_heights_and_land_on_time() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/GameMap.dat").exists() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let map = Map::load(&mut assets, 1002).unwrap();
    let mut player = Player::new(&map, Some([440, 390]), [Duration::from_millis(200); 4]).unwrap();
    // Recording frames 142 and 166. Model frame 12's lowest dark shoe
    // pixel is relative to the role origin, above the ground at y=449.
    for (target, shoe_offset, observed_y) in [([434, 383], -31., 293.), ([432, 379], -21., 346.)] {
        let airborne = jump_facing(player.position, target.map(|v| v as f32)).unwrap();
        player.jump(&map, target, CLIP).unwrap();
        assert_eq!(
            player.segment.as_ref().unwrap().duration,
            Duration::from_millis(825)
        );
        player.tick(&map, 0.4125);
        assert_eq!(player.facing, airborne);
        let shoe_y = 449. + shoe_offset - player.height;
        assert!((shoe_y - observed_y).abs() < 4., "{target:?} y={shoe_y}");
        // Two f32 half-steps fall a few nanoseconds short of 825 ms.
        player.tick(&map, 0.413);
        assert!(!player.moving());
        assert_eq!(player.action, Action::Idle);
        // Original frames 178–180 match direction 3 after the second leg.
        assert_eq!(player.facing, -std::f32::consts::PI);
        assert_eq!(player.cell(), target);
        assert_eq!(player.height, 0.);
    }
}

#[test]
fn twin_city_bridge_jump_matches_recorded_terrain_motion() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/GameMap.dat").exists() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let map = Map::load(&mut assets, 1002).unwrap();
    let mut player = Player::new(&map, Some([443, 443]), [Duration::from_millis(200); 4]).unwrap();
    let start = map.project(player.position);
    player.jump(&map, [440, 431], CLIP).unwrap();
    assert_eq!(
        player.segment.as_ref().unwrap().duration,
        Duration::from_millis(1050)
    );
    // Recording 205800. Align by the staircase's horizontal displacement
    // because the video contains duplicate frames. Check the other axis
    // independently. The shadow follows the ground throughout the jump.
    let mut elapsed = 0.;
    for (left, down) in [
        (69., 57.),
        (125., 105.),
        (138., 114.),
        (216., 179.),
        (276., 229.),
    ] {
        let time = 1.05 * left / 288.;
        player.tick(&map, time - elapsed);
        elapsed = time;
        let ground = map.project(player.position);
        assert!((start[1] - ground[1] - down).abs() <= 1.1);
        assert_eq!(player.action, Action::Jump);
        if left == 138. {
            assert!((player.height - 203.2).abs() < 0.2);
        }
    }
    player.tick(&map, 1.051 - elapsed);
    assert_eq!(player.cell(), [440, 431]);
    assert_eq!(player.height, 0.);
    assert_eq!(player.action, Action::Idle);
    let end = map.project(player.position);
    assert_eq!([start[0] - end[0], start[1] - end[1]], [-288., 240.]);
}

#[test]
fn faction_black_jump_projects_only_clearance_over_the_current_layer() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/GameMap.dat").exists() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let map = Map::load(&mut assets, 1037).unwrap();
    for (start, end) in [([225, 226], [235, 226]), ([235, 226], [225, 226])] {
        let mut player = Player::new(&map, Some(start), [Duration::from_millis(200); 4]).unwrap();
        player.jump(&map, end, CLIP).unwrap();
        // The 25-frame clip takes 1 s. At a quarter of the jump the
        // ground is clear. At the midpoint a scene adds 25 to the base.
        player.tick(&map, 0.25);
        assert!((player.height - 164.).abs() < 0.01);
        player.tick(&map, 0.25);
        assert_eq!(player.position, [230., 226.]);
        assert!((player.height - (25. + 139. * std::f32::consts::SQRT_2)).abs() < 0.01);
        player.tick(&map, 0.5);
        assert_eq!(player.cell(), end);
        assert_eq!(player.height, 0.);
        let direction = if end[0] > start[0] { 6. } else { 2. };
        assert_eq!(
            player.facing,
            -(direction + 1.) * std::f32::consts::FRAC_PI_4
        );
    }
}

#[test]
fn jump_uses_layer_offset_of_highest_sample_without_changing_landing() {
    let mut map = flat_map(12);
    let from = [2., 2.];
    let to = [6., 4.];
    let flat = JumpArc::flat(from, to).height(0.5);
    map.base_elevations = vec![20; 144];
    for c in &mut map.data.cells {
        c.elevation = 20;
    }
    // The first half-tile tie rounds toward (3,3). The adjacent obstacle
    // still participates in collision checks but does not set the arc.
    map.data.cells[2 * 12 + 3].elevation = 120;
    map.data.cells[3 * 12 + 3].elevation = 75;
    map.data.cells[3 * 12 + 4].elevation = 75;
    map.base_elevations[3 * 12 + 4] = 70;
    map.data.cells[2 * 12 + 2].elevation = 30;
    map.data.cells[4 * 12 + 6].elevation = 40;
    let arc = JumpArc::on_map(&map, from, to);
    assert_eq!(arc.height(0.5), flat + 55.);
    assert!(arc.height(0.25) < arc.height(0.75));
    assert_eq!(arc.height(1.), 0.);
    let mut player = Player::new(&map, Some([2, 2]), [Duration::from_millis(200); 4]).unwrap();
    player.jump(&map, [6, 4], CLIP).unwrap();
    player.tick(&map, 0.4125);
    // The midpoint lift is 5 even though the first maximum added 55.
    let projected = 5. + (flat + 50.) * std::f32::consts::SQRT_2;
    assert!((player.height - projected).abs() < 0.01);
    assert_eq!(arc.screen_height(&map, [3., 3.], 0.01), arc.height(0.01));
    assert_eq!(arc.screen_height(&map, [99., 0.], 0.5), arc.height(0.5));
    player.tick(&map, 0.5);
    assert_eq!(player.cell(), [6, 4]);
    assert_eq!(player.height, 0.);
}
const CLIP: JumpClip = JumpClip {
    frames: 25,
    interval_ms: 33,
};

#[test]
fn jumps_keep_the_clicked_tile_or_reject_without_starting_a_pose() {
    let mut map = flat_map(32);
    let start = [5, 5];
    assert_eq!(network_jump(&map, start, [21, 9]), Ok([21, 9]));
    assert_eq!(network_jump(&map, start, [21, 10]), Err(TOO_FAR));
    assert_eq!(
        network_jump(&map, start, [i32::MAX, i32::MIN]),
        Err(TOO_FAR)
    );
    assert_eq!(network_jump(&map, start, [-1, 5]), Err(BAD_LANDING));
    map.data.cells[5 * 32 + 12].access = 1;
    assert_eq!(network_jump(&map, start, [12, 5]), Err(BAD_LANDING));
    assert_eq!(network_jump(&map, start, [13, 5]), Ok([13, 5]));
    let mut player = straight_route(false);
    player.position = [5., 5.];
    player.route.clear();
    for (to, reason) in [([12, 5], BAD_LANDING), ([22, 5], TOO_FAR)] {
        assert_eq!(player.jump(&map, to, CLIP), Err(reason));
        assert!(player.segment.is_none());
        assert_eq!(player.action_instance, 0);
    }
}

#[test]
fn only_living_actors_at_the_landing_block_a_jump() {
    use sandbox_net::actors::{Actor, Motion, Spawn};
    let mut raw = [0; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&400001u32.to_le_bytes());
    let mut actor = Actor::new(Spawn::decode(&raw).unwrap(), std::time::Instant::now());
    actor.position = [12, 5];
    let check = |a: &Actor| check_jump_occupants([12, 5], std::iter::once(a));
    assert_eq!(check(&actor), Err(BAD_LANDING));
    actor.motion = Motion::Dead;
    assert_eq!(check(&actor), Ok([12, 5]));
    actor.motion = Motion::Idle;
    actor.spawn.flags = 0x20;
    assert_eq!(check(&actor), Ok([12, 5]));
    actor.spawn.flags = 0;
    actor.position = [11, 5];
    assert_eq!(check(&actor), Ok([12, 5]));
}

#[test]
fn supplied_castle_walls_reject_the_whole_jump_in_both_directions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/GameMap.dat").exists() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    for (id, a, b) in [
        (1038, [178, 213], [178, 198]), // raised courtyard
        (1038, [140, 214], [140, 199]),
        (1038, [139, 214], [145, 200]),
        (1038, [227, 165], [212, 165]),
        (1550, [212, 140], [225, 140]),
        (1561, [212, 140], [225, 140]),
        (1000, [375, 73], [381, 73]),
    ] {
        let map = Map::load(&mut assets, id).unwrap();
        for (start, end) in [(a, b), (b, a)] {
            assert!(map.walkable(start), "{id} {start:?}");
            assert!(map.walkable(end), "{id} {end:?}");
            assert_eq!(
                network_jump(&map, start.map(|x| x as u16), end),
                Err(TOO_HIGH),
                "{id} {start:?}"
            );
            let mut player = straight_route(false);
            player.position = start.map(|x| x as f32);
            player.route.clear();
            assert_eq!(
                player.jump(&map, end, CLIP),
                Err("You can't jump that high!")
            );
            assert!(player.segment.is_none());
            assert_eq!(player.action_instance, 0);
        }
    }
}

#[test]
fn corners_gates_and_low_obstacles_have_distinct_jump_rules() {
    use sandbox_data::map::{DMap, MapCell};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/5065/map/map/faction.DMap");
    if !root.exists() {
        return;
    }
    let mut map = Map {
        base_elevations: Vec::new(),
        id: 1038,
        gates: Default::default(),
        sprites: Vec::new(),
        sprite_grid: crate::map::SpriteGrid::build(&[]),
        parallax_layers: Vec::new(),
        extent: [0.; 2],
        data: DMap::parse(&std::fs::read(root).unwrap()).unwrap(),
    };
    assert_eq!(network_jump(&map, [165, 211], [165, 208]), Ok([165, 208]));
    let mut bytes = [0u8; 28];
    bytes[..8].copy_from_slice(&[28, 0, 85, 4, 1, 0, 0, 0]);
    bytes[8] = 100;
    bytes[12] = 100;
    bytes[16..25].copy_from_slice(&[163, 0, 210, 0, 241, 0, 26, 0, 21]);
    let npc = sandbox_net::packet::NpcInfo::decode(&bytes).unwrap();
    map.gates = sandbox_net::pathing::Gates::visible(1038, std::iter::once(&npc));
    assert_eq!(network_jump(&map, [165, 214], [165, 208]), Err(TOO_HIGH));
    assert_eq!(network_jump(&map, [165, 214], [165, 210]), Err(TOO_HIGH));
    assert_eq!(network_jump(&map, [165, 214], [165, 211]), Ok([165, 211]));
    let i = 214 * map.data.width as usize + 166;
    map.data.cells[i] = MapCell {
        access: 1,
        surface: 0,
        elevation: 220,
    };
    assert_eq!(network_jump(&map, [165, 214], [168, 217]), Err(TOO_HIGH));
    map.data.cells[i].elevation = 50;
    assert_eq!(
        network_jump(&map, [165, 214], [166, 214]),
        Err("You can't stop here!")
    );
    assert_eq!(network_jump(&map, [165, 214], [168, 217]), Ok([168, 217]));
    assert_eq!(network_jump(&map, [165, 214], [169, 214]), Ok([169, 214]));
    assert_eq!(network_jump(&map, [168, 214], [166, 214]), Err(BAD_LANDING));
}

#[test]
fn mystical_castle_stairs_allow_relative_200_unit_climbs_at_high_elevation() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/GameMap.dat").exists() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let map = Map::load(&mut assets, 1001).unwrap();
    for (start, end) in [
        ([296, 201], [286, 198]),
        ([286, 198], [296, 201]),
        ([277, 196], [273, 184]),
        ([273, 184], [277, 196]),
    ] {
        assert_eq!(
            network_jump(&map, start.map(|v| v as u16), end),
            Ok(end.map(|v| v as u16)),
            "{start:?} -> {end:?}"
        );
    }
    // Crossing the elev=5000 cliff wall is still rejected as too high.
    assert_eq!(network_jump(&map, [276, 185], [278, 183]), Err(TOO_HIGH));
}
