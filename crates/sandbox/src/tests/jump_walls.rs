use super::*;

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
                player.jump(&map, end, Duration::from_millis(600)),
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
    assert_eq!(network_jump(&map, [168, 214], [166, 214]), Ok([167, 214]));
}
