use super::*;
impl Character {
    // A different explicit transform must still go through TransForm.ini.
    pub fn ghost_body(lookface: u32, flags: u64) -> Option<u32> {
        match sandbox_net::actors::transform_id(lookface) {
            body @ (98 | 99) => Some(body),
            0 if flags & 0x400 != 0 => Some(if matches!(lookface % 1000, 1 | 2) {
                99
            } else {
                98
            }),
            _ => None,
        }
    }
    pub fn load_ghost(assets: &mut Assets, body: u32) -> Result<Self> {
        let (look, scale) = Self::transform_look(assets, body * 10_000_000, 0)
            .filter(|(look, _)| *look == body)
            .ok_or("Unexpected ghost transform")?;
        let mut model = Self::load_with_profession(
            assets,
            look,
            None,
            Some(&Appearance {
                name: String::new(),
                hair: 0,
                health: 0,
                items: Vec::new(),
            }),
        )?;
        model.display_scale = scale;
        Ok(model)
    }
    pub fn load(assets: &mut Assets, body: u32) -> Result<Self> {
        Self::load_with_profession(assets, body, None, None)
    }
    pub fn load_preview(assets: &mut Assets, body: u32, profession: u16) -> Result<Self> {
        Self::load_with_profession(assets, body, Some(profession), None)
    }
    pub fn transform_look(assets: &mut Assets, lookface: u32, flags: u64) -> Option<(u32, f32)> {
        let transform = sandbox_net::actors::transform_id(lookface);
        if transform != 0 {
            if let Ok(bytes) = assets.read("ini/TransForm.ini") {
                let table = SectionCatalog::parse(&bytes);
                if let Some(section) = table.section(&transform.to_string()) {
                    let look = section
                        .first("Look")
                        .and_then(|v| v.trim().parse::<u32>().ok())
                        .filter(|v| *v != 0)
                        .unwrap_or(transform);
                    let scale = section
                        .first("Scale")
                        .and_then(|v| v.trim().parse::<f32>().ok())
                        .map_or(1.0, |v| (v / 100.0).clamp(0.05, 10.0));
                    return Some((look, scale));
                }
            }
            if matches!(transform, 98 | 99) {
                return Some((transform, 1.0));
            }
        }
        if flags & 0x400 != 0 {
            let female = matches!(lookface % 1000, 1 | 2);
            return Some((if female { 99 } else { 98 }, 1.0));
        }
        None
    }
    pub fn load_online(assets: &mut Assets, world: &sandbox_net::packet::World) -> Result<Self> {
        Self::load_online_with_flags(assets, world, 0)
    }
    /// Loads the human equipment-window preview character even when the hero is
    /// transformed into a ghost (`98`/`99` or status `0x400`).
    pub fn load_online_human(
        assets: &mut Assets,
        world: &sandbox_net::packet::World,
    ) -> Result<Self> {
        let mut human_world = world.clone();
        if matches!(
            sandbox_net::actors::transform_id(human_world.character.lookface),
            98 | 99
        ) {
            human_world.character.lookface %= 10_000_000;
        }
        Self::load_online_with_flags(assets, &human_world, 0)
    }
    pub fn load_online_with_flags(
        assets: &mut Assets,
        world: &sandbox_net::packet::World,
        flags: u64,
    ) -> Result<Self> {
        if let Some((body, scale)) = Self::transform_look(assets, world.character.lookface, flags) {
            let appearance = Appearance {
                name: world.character.name.clone(),
                hair: 0,
                health: u32::from(world.character.health),
                items: Vec::new(),
            };
            let mut character = Self::load_with_profession(assets, body, None, Some(&appearance))?;
            character.display_scale = scale;
            return Ok(character);
        }
        let body = match world.character.lookface % 10000 {
            1003 => 3,
            1004 => 4,
            2001 => 1,
            2002 => 2,
            _ => return Err("Unsupported server character body".into()),
        };
        let profession = match world.character.profession {
            10..=15 => 10,
            20..=25 => 20,
            40..=45 => 40,
            100..=145 | 152..=155 => 100,
            _ => return Err("Unsupported server character profession".into()),
        };
        // Reject ambiguous equipment instead of selecting arbitrary item order.
        for slot in [1, 3, 4, 5, 9] {
            if world.items.iter().filter(|i| i.slot == slot).count() > 1 {
                return Err(format!("Duplicate server equipment slot {slot}").into());
            }
        }
        let appearance = Appearance {
            name: world.character.name.clone(),
            hair: world.character.hair,
            health: u32::from(world.character.health),
            items: world
                .items
                .iter()
                .map(|i| Gear {
                    slot: i.slot,
                    kind: i.kind,
                    color: i.color,
                })
                .collect(),
        };
        Self::load_with_profession(assets, body, Some(profession), Some(&appearance))
    }
    pub fn load_actor(assets: &mut Assets, spawn: &sandbox_net::actors::Spawn) -> Result<Self> {
        let human = spawn.human();
        if human
            && let Some((body, scale)) = Self::transform_look(assets, spawn.lookface, spawn.flags)
        {
            let appearance = Appearance {
                name: spawn.name().to_owned(),
                hair: 0,
                health: spawn.health,
                items: Vec::new(),
            };
            let mut character = Self::load_with_profession(assets, body, None, Some(&appearance))?;
            character.display_scale = scale;
            return Ok(character);
        }
        let body = spawn.lookface % 1000;
        if body == 0 || human && !(1..=4).contains(&body) {
            return Err("Unsupported remote body/transform".into());
        }
        let slots = [9, 1, 3, 4, 5];
        let appearance = Appearance {
            name: spawn.name().to_owned(),
            hair: if human { spawn.hair } else { 0 },
            health: spawn.health,
            items: slots
                .into_iter()
                .zip(spawn.equipment)
                .filter(|(_, kind)| *kind != 0)
                .map(|(slot, kind)| Gear {
                    slot,
                    kind,
                    color: match slot {
                        1 => spawn.colors[0],
                        3 => spawn.colors[1],
                        5 => spawn.colors[2],
                        _ => 0,
                    },
                })
                .collect(),
        };
        let mut character = Self::load_with_profession(assets, body, None, Some(&appearance))?;
        if !human {
            if let Ok(bytes) = assets.read("ini/ActionCtrl.ini") {
                character.flight = flight::Controls::parse(&bytes, body, character.weapon_action);
            }
            let mut bytes = assets.read("ini/Monster.dat")?;
            sandbox_data::dat::decrypt(&mut bytes, 0);
            let definitions = SectionCatalog::parse(&bytes);
            if let Some(definition) = definitions.section(spawn.name()) {
                character.monster_power = super::MonsterPower::parse(definition);
                character.display_scale = definition
                    .first("ZoomPercent")
                    .unwrap_or("100")
                    .parse::<f32>()?
                    / 100.;
                character.maximum_health = definition.first("MaxLife").unwrap_or("0").parse()?;
                character.body_type = definition
                    .first("BodyType")
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(0);
                character.plain_death = definition
                    .first("ActResCtrl")
                    .and_then(|v| v.trim().parse::<u32>().ok())
                    .is_some_and(|v| v & 1 != 0);
            }
            if !(0.05..=10.).contains(&character.display_scale) {
                return Err("Invalid monster display scale".into());
            }
        }
        Ok(character)
    }
}
