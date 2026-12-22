use super::*;
#[test]
fn ghost_portrait_reuse_ignores_health_and_transform_but_checks_equipment() {
    use sandbox_net::packet::{ItemInfo, UserInfo, WorldLocation};
    let mut world = World {
        character: UserInfo {
            identity: 1_000_001,
            name: "Hero".into(),
            mate: String::new(),
            lookface: 1003,
            level: 1,
            profession: 10,
            hair: 410,
            health: 93,
            raw: vec![],
        },
        location: WorldLocation {
            map: 1038,
            x: 50,
            y: 64,
            facing: 0,
        },
        items: vec![ItemInfo {
            identity: 1,
            kind: 410003,
            mode: 0,
            slot: 4,
            color: 3,
            raw: [0; 44],
        }],
    };
    let original = HumanLook::from_world(&world);
    let restore = |world: &World, flags| {
        HumanLook::from_world(world).can_restore_portrait(
            Some(&original),
            world.character.lookface,
            flags,
        )
    };
    assert!(restore(&world, 0));
    assert!(restore(&world, 1 << 33));
    for flags in [0x20, 0x400, 0x420] {
        assert!(!restore(&world, flags));
    }
    for transform in [11, 98, 99] {
        world.character.lookface = transform * 10_000_000 + 1003;
        assert!(!restore(&world, 0));
    }
    world.character.lookface = 1003;
    world.items[0].color = 4;
    assert!(!restore(&world, 0));
    world.items[0].color = 3;
    world.character.health = 0;
    world.character.lookface += 980_000_000;
    assert!(original == HumanLook::from_world(&world));
    world.items[0].color = 4;
    assert!(original != HumanLook::from_world(&world));
    world.items[0].color = 3;
    world.items.push(world.items[0].clone());
    assert!(original != HumanLook::from_world(&world));
}
#[test]
fn network_completion_is_not_world_readiness_and_preparation_counts_real_work() {
    let p = Progress::default();
    assert_eq!(p.status().0, 0.45);
    p.stage.store(1, Ordering::Relaxed);
    assert_eq!(p.status().0, 0.55);
    p.total.store(100, Ordering::Relaxed);
    p.stage.store(2, Ordering::Relaxed);
    let empty = p.status().0;
    p.decoded.store(50, Ordering::Relaxed);
    let decoded = p.status().0;
    p.uploaded.store(50, Ordering::Relaxed);
    let uploaded = p.status().0;
    assert!(empty < decoded && decoded < uploaded && uploaded < 1.0);
    p.decoded.store(100, Ordering::Relaxed);
    p.uploaded.store(100, Ordering::Relaxed);
    assert!((p.status().0 - 0.94).abs() < 0.0001);
}
