//! Reconstruct presentation from a private capture without starting a session.
use super::*;
use serde_json::Value;

fn rows<'a>(report: &'a Value, key: &str, limit: usize) -> Result<&'a [Value]> {
    match report.get(key) {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(rows)) if rows.len() <= limit => Ok(rows),
        _ => Err(format!("Invalid or excessive captured {key}").into()),
    }
}

pub fn captured_entities(
    report: &Value,
    hero: u32,
    width: u32,
    height: u32,
) -> Result<sandbox_net::entities::Snapshot> {
    let mut entities = sandbox_net::entities::Entities::default();
    entities.set_local_identity(hero);
    let inside = |[x, y]: [u16; 2]| u32::from(x) < width && u32::from(y) < height;
    for row in rows(report, "npcs", 512)? {
        let npc = sandbox_net::packet::NpcInfo::decode(&raw(&row["rawHex"], 276)?)?;
        if !inside([npc.x, npc.y]) || npc.lookface % 10 > 7 {
            return Err("NPC position/facing outside the map profile".into());
        }
        entities.upsert(npc)?;
    }
    for row in rows(report, "actors", 512)? {
        let actor = sandbox_net::actors::Spawn::decode(&raw(&row["rawHex"], 1024)?)?;
        if actor.identity == hero {
            continue;
        }
        if !inside(actor.position) {
            return Err("Captured actor outside the map".into());
        }
        entities.spawn(actor)?;
    }
    entities
        .snapshot(None)
        .ok_or_else(|| "Missing capture entities".into())
}

pub fn captured_status(
    world: sandbox_net::packet::World,
    captured: &serde_json::Value,
) -> Result<sandbox_net::state::Snapshot> {
    let mut state = sandbox_net::state::State::default();
    state.initialize(world.character)?;
    for item in world.items {
        state.item(item)?;
    }
    for skill in rows(captured, "skills", 256)? {
        // Visual reconstruction from observed fields; not a wire replay.
        state.skill(sandbox_net::combat::Skill {
            identity: u16::try_from(
                skill["identity"]
                    .as_u64()
                    .ok_or("Missing captured skill ID")?,
            )?,
            level: u16::try_from(
                skill["level"]
                    .as_u64()
                    .ok_or("Missing captured skill level")?,
            )?,
            experience: u32::try_from(
                skill["experience"]
                    .as_u64()
                    .ok_or("Missing captured skill EXP")?,
            )?,
            raw: [0; 12],
        })?;
    }
    state.snapshot().ok_or_else(|| "Missing UI snapshot".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn optional_capture_lists_are_bounded_and_missing_lists_are_empty() {
        let empty = captured_entities(&json!({}), 1, 20, 20).unwrap();
        assert!(empty.actors.is_empty() && empty.npcs.is_empty() && empty.events.is_empty());
        assert!(rows(&json!({"skills": vec![0; 257]}), "skills", 256).is_err());
        assert!(rows(&json!({"actors": vec![0; 513]}), "actors", 512).is_err());
        assert!(captured_entities(&json!({"npcs": {}}), 1, 20, 20).is_err());
        assert!(captured_entities(&json!({"actors": [{"rawHex": "bad"}]}), 1, 20, 20).is_err());
    }
}
