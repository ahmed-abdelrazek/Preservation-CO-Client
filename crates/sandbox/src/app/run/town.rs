use super::*;
use sandbox_data::offline_town::{Post, Town};
use sandbox_net::actors::{Actor, Spawn};
use std::collections::HashSet;

// A repeatable spread over each patrol rectangle. The baseline does not
// contain the individual positions chosen by the running NPC server.
fn patrol_tiles(post: &Post, mut available: impl FnMut([u16; 2]) -> bool) -> Result<Vec<[u16; 2]>> {
    let [w, h] = post.size.map(u32::from);
    let area = w * h;
    if area == 0 || area > 100_000 || u32::from(post.count) > area {
        return Err("Invalid guard area".into());
    }
    let mut tiles = Vec::new();
    // 104729 is prime and larger than the accepted area, so the walk
    // visits every cell once even when rectangles overlap.
    let mut index = post.id % area;
    for _ in 0..area {
        if tiles.len() == usize::from(post.count) {
            break;
        }
        let tile = [
            (u32::from(post.origin[0]) + index % w).try_into()?,
            (u32::from(post.origin[1]) + index / w).try_into()?,
        ];
        if available(tile) {
            tiles.push(tile);
        }
        index = (index + 104729) % area;
    }
    if tiles.len() != usize::from(post.count) {
        return Err(format!("Not enough guard tiles in generator {}", post.id).into());
    }
    Ok(tiles)
}

pub(in crate::app) fn populate(
    path: &std::path::Path,
    map: &map::Map,
    scene: &mut npc::Scene,
) -> Result<()> {
    if std::fs::metadata(path)?.len() > 256 * 1024 {
        return Err("Oversized local town".into());
    }
    let mut town: Town = serde_json::from_slice(&std::fs::read(path)?)?;
    if town.map != map.id
        || town.npcs.len() > 512
        || town.guards.len() > 512
        || town
            .guards
            .iter()
            .map(|p| usize::from(p.count))
            .sum::<usize>()
            > 512
    {
        return Err("Invalid offline town limits".into());
    }
    let mut npcs = std::mem::take(&mut scene.records);
    for row in town.npcs {
        let [x, y] = row.position;
        if u32::from(x) >= map.data.width || u32::from(y) >= map.data.height || row.look % 10 > 7 {
            return Err(format!("Invalid town NPC {}", row.id).into());
        }
        // Native 2030 empty-name layout selects the authored npc.ini label.
        let mut bytes = [0_u8; 20];
        bytes[..2].copy_from_slice(&20u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&2030u16.to_le_bytes());
        bytes[4..8].copy_from_slice(&row.id.to_le_bytes());
        for (field, value) in bytes[8..18]
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip([x, y, row.look, row.kind, row.sort])
        {
            field.copy_from_slice(&value.to_le_bytes());
        }
        if row.name.len() > 64 {
            return Err("Invalid offline NPC name".into());
        }
        scene.offline_names.insert(row.id, row.name);
        npcs.entry(row.id)
            .or_insert(sandbox_net::packet::NpcInfo::decode(&bytes)?);
    }
    let mut actors = std::mem::take(&mut scene.actors.records);
    let mut occupied: HashSet<_> = npcs
        .values()
        .map(|n| [n.x, n.y])
        .chain(actors.values().map(|a| a.position))
        .collect();
    let now = Instant::now();
    let mut identity = 800_000;
    town.guards.sort_by_key(|p| (p.size != [1, 1], p.id));
    for post in town.guards {
        if !matches!(post.look, 900 | 910)
            || post.name.len() > 32
            || (0..2).any(|i| {
                u32::from(post.origin[i]) + u32::from(post.size[i])
                    > [map.data.width, map.data.height][i]
            })
        {
            return Err("Invalid local guard post".into());
        }
        let fixed = post.size == [1, 1];
        if fixed
            && actors
                .values()
                .any(|a| a.position == post.origin && a.spawn.lookface == post.look)
        {
            continue;
        }
        let tiles = patrol_tiles(&post, |tile| {
            fixed || (map.walkable(tile.map(i32::from)) && !occupied.contains(&tile))
        })?;
        for position in tiles {
            occupied.insert(position);
            while actors.contains_key(&identity)
                || npcs.contains_key(&identity)
                || identity == scene.local_identity
            {
                identity += 1;
            }
            let spawn = Spawn {
                identity,
                position,
                lookface: post.look,
                health: post.health.into(),
                level: post.level,
                names: vec![post.name.clone()],
                facing: (post.id % 8) as u8,
                flags: 0,
                guild: 0,
                rank: 0,
                equipment: [0; 5],
                colors: [0; 3],
                hair: 0,
                action: 0,
                raw: Vec::new(),
            };
            actors.insert(identity, Actor::new(spawn, now));
            identity += 1;
        }
    }
    if actors.len() > 512 || npcs.len() > 512 {
        return Err("Combined scene exceeds offline limits".into());
    }
    if scene.local_identity == 0 {
        scene.local_identity = u32::MAX;
    }
    scene.replace(sandbox_net::entities::Snapshot {
        revision: 1,
        npcs: npcs.into_values().collect(),
        actors: actors.into_values().collect(),
        events: Vec::new(),
    });
    Ok(())
}

pub(super) fn check_models(assets: &mut Assets, scene: &npc::Scene) -> Result<()> {
    let catalog = npc::Catalog::load(assets)?;
    let mut appearances = HashSet::new();
    let mut missing = HashSet::new();
    for n in scene.records.values() {
        if appearances.insert(n.lookface / 10)
            && let Err(err) = catalog.model(assets, n.lookface / 10)
        {
            if !scene.offline_names.contains_key(&n.identity) {
                return Err(err);
            }
            missing.insert(n.lookface / 10);
            println!("Label only: NPC {} look {}: {err}", n.identity, n.lookface);
        }
    }
    let mut guards = HashSet::new();
    let mut count = 0;
    for actor in scene
        .actors
        .records
        .values()
        .filter(|a| matches!(a.spawn.lookface, 900 | 910))
    {
        count += 1;
        if guards.insert(actor.spawn.lookface) {
            character::Character::load_actor(assets, &actor.spawn)?;
        }
    }
    println!(
        "Town: {} NPCs ({} loaded appearances, {} label only), {count} guards ({} appearances)",
        scene.records.len(),
        appearances.len() - missing.len(),
        missing.len(),
        guards.len()
    );
    Ok(())
}

#[test]
fn patrols_skip_blocked_tiles_and_stay_inside_their_rectangle() {
    let post = Post {
        id: 1,
        origin: [10, 20],
        size: [3, 2],
        count: 5,
        look: 910,
        name: "Guard2".into(),
        level: 1,
        health: 1,
    };
    let tiles = patrol_tiles(&post, |p| p != [11, 20]).unwrap();
    assert_eq!(tiles.iter().collect::<HashSet<_>>().len(), 5);
    assert!(
        tiles
            .iter()
            .all(|&[x, y]| (10..13).contains(&x) && (20..22).contains(&y) && [x, y] != [11, 20])
    );
    assert!(patrol_tiles(&post, |_| false).is_err());
}
