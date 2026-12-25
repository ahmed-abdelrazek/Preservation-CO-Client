use super::*;
impl Character {
    pub(super) fn load_with_profession(
        assets: &mut Assets,
        body: u32,
        profession: Option<u16>,
        online: Option<&Appearance>,
    ) -> Result<Self> {
        // Local display equipment, using the same level range as character.ini.
        // These are preview appearances, not server inventory grants.
        let equipment = match profession {
            None => None,
            Some(10) => Some((130_109, 420_239, 480_239)),
            Some(20) => Some((131_109, 410_339, 900_109)),
            Some(40) => Some((133_109, 500_329, 0)),
            Some(100) => Some((134_109, 421_339, 0)),
            _ => return Err("Invalid starting profession".into()),
        };
        if body == 0 || body > 999 || online.is_none() && !(1..=4).contains(&body) {
            return Err("--body must be 1, 2, 3 or 4".into());
        }
        let profile = SectionCatalog::parse(include_bytes!("../../../../character.ini"));
        let profile = profile
            .section("Character")
            .ok_or("Character profile missing")?;
        let number = |key: &str| -> Result<u32> {
            if let Some(world) = online {
                let item = |slot| world.items.iter().find(|i| i.slot == slot);
                let armor = item(9).or_else(|| item(3));
                return Ok(match key {
                    "Armor" => armor.map_or(0, |i| i.kind),
                    "ArmorColor" => armor.map_or(0, |i| u32::from(i.color)),
                    "RightWeapon" => item(4).map_or(0, |i| i.kind),
                    "LeftWeapon" => item(5).map_or(0, |i| i.kind),
                    "Hair" => u32::from(world.hair),
                    "Health" => world.health,
                    "MaximumHealth" => 0, // Not present in user-info; do not invent it.
                    _ => return Err(format!("Unknown online appearance field {key}").into()),
                });
            }
            if let Some((armor, right, left)) = equipment {
                match key {
                    "Armor" => return Ok(armor),
                    "RightWeapon" => return Ok(right),
                    "LeftWeapon" => return Ok(left),
                    _ => {}
                }
            }
            Ok(profile
                .first(key)
                .ok_or_else(|| format!("Missing profile {key}"))?
                .parse()?)
        };
        let armor = SectionCatalog::parse(&assets.read("ini/armor.ini")?);
        let entry = armor
            .section(&(body * 1_000_000 + number("Armor")? / 10 * 10).to_string())
            .ok_or("Missing armor in armor.ini")?;
        let models = IdPathCatalog::parse(&assets.read("ini/3dobj.ini")?);
        let textures = IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
        let motions = IdPathCatalog::parse(&assets.read("ini/3dmotion.ini")?);
        let model_id = entry.first("Mesh0").ok_or("Missing Mesh0")?.parse()?;
        let texture_id: u32 = entry.first("Texture0").ok_or("Missing Texture0")?.parse()?;
        // Native armor dye selects the texture's hundreds digit; 2 is Black Tulip.
        // Keep the authored mesh and texture family for each class/body.
        let armor_color = number("ArmorColor")?;
        if !((2..=9).contains(&armor_color) || online.is_some() && armor_color == 0) {
            return Err("ArmorColor must be a native dye index from 2 to 9".into());
        }
        let texture_id = if armor_color == 0 {
            texture_id
        } else {
            texture_id / 1000 * 1000 + armor_color * 100 + texture_id % 100
        };
        let doc = C3Document::parse(
            &assets.read(models.get(model_id).ok_or("Body model missing")?.as_str())?,
        )?;
        let index = doc
            .meshes
            .iter()
            .position(|m| m.name == "v_body")
            .or_else(|| (body > 4 && !doc.meshes.is_empty()).then_some(0))
            .ok_or("Body mesh missing")?;
        let mesh = doc.meshes[index].clone();
        let right = number("RightWeapon")?;
        let left = number("LeftWeapon")?;
        let weapon_action =
            sandbox_data::weapon_action::resolve_weapon_action(Some(right), Some(left));
        // TransForm.ini lists 367 but 3DMotion.ini omits its entire family.
        // Use the clips authored for its exact Mesh0, as 267 does. Keep
        // appearance, scale, and all server-visible state on the real body.
        let motion_body =
            if body == 367 && model_id == 207_000_000 && motions.get(367_000_100).is_none() {
                207
            } else {
                body
            };
        // The supplied catalog lists body 2's airborne bow death but its
        // file is absent. Use the existing body 1 fallback only if missing.
        let mut motion = |action: Action| -> Result<C3Document> {
            let path = std::iter::once(action)
                .chain(action.paired_action())
                .chain(action.fallback())
                .flat_map(|action| {
                    let action = action.catalog_id();
                    let keys = [
                        motion_body * 1_000_000 + weapon_action * 1000 + action,
                        1_000_000 + weapon_action * 1000 + action,
                        motion_body * 1_000_000 + action,
                        1_000_000 + action,
                    ];
                    keys.into_iter()
                        .filter(move |key| body <= 4 || key / 1_000_000 == motion_body)
                })
                .find_map(|key| motions.get(key))
                .or_else(|| {
                    (body > 4)
                        .then(|| motions.get(motion_body * 1_000_000 + 100))
                        .flatten()
                })
                .ok_or("Body action missing")?;
            let path = if path.as_str().eq_ignore_ascii_case("c3/0002/500/550.c3")
                && !assets.installed(path)?
            {
                motions.get(1_500_550).ok_or("Bow death fallback missing")?
            } else {
                path
            };
            Ok(C3Document::parse(&assets.read(path.as_str())?)?)
        };
        let actions = Action::ALL
            .into_iter()
            .map(&mut motion)
            .collect::<Result<Vec<_>>>()?;
        let mut parts = vec![Part {
            mesh,
            texture: textures
                .get(texture_id)
                .ok_or("Body texture missing")?
                .as_str()
                .to_owned(),
            local: None,
            track: index,
            effect: None,
        }];
        let effects = crate::weapon_effects::Catalog::load(assets)?;
        let mut particles = Vec::new();
        let mut weapons = Vec::new();
        let head_item = online.and_then(|w| w.items.iter().find(|i| i.slot == 1));
        let garment = online
            .and_then(|w| w.items.iter().find(|i| i.slot == 9))
            .map(|i| i.kind);
        let armor = online
            .and_then(|w| w.items.iter().find(|i| i.slot == 3))
            .map(|i| i.kind);
        let hair = u16::try_from(number("Hair")?).unwrap_or(0);
        let resolved_head = resolve_head_key(head_item.map(|i| i.kind), garment, armor, hair);
        let head_key = resolved_head.map_or(0, |key| body * 1_000_000 + key);
        for (catalog, key, attachment, slot) in [
            ("ini/armet.ini", head_key, "v_armet", None),
            (
                "ini/weapon.ini",
                right,
                sandbox_data::weapon_action::weapon_socket(
                    right,
                    sandbox_data::weapon_action::WeaponSlot::Main,
                ),
                Some(sandbox_data::weapon_action::WeaponSlot::Main),
            ),
            (
                "ini/weapon.ini",
                left,
                sandbox_data::weapon_action::weapon_socket(
                    left,
                    sandbox_data::weapon_action::WeaponSlot::Off,
                ),
                Some(sandbox_data::weapon_action::WeaponSlot::Off),
            ),
        ] {
            if key == 0 {
                continue;
            }
            let definition = SectionCatalog::parse(&assets.read(catalog)?);
            let entry = definition
                .section(&key.to_string())
                .ok_or_else(|| format!("Missing part {key} in {catalog}"))?;
            let model = entry.first("Mesh0").ok_or("Part Mesh0 missing")?.parse()?;
            let mut texture: u32 = entry
                .first("Texture0")
                .ok_or("Part Texture0 missing")?
                .parse()?;
            if catalog == "ini/armet.ini"
                && resolved_head.is_some_and(|k| k / 1000 != 119)
                && let Some(head) = head_item
                && head.color != 0
            {
                if !(2..=9).contains(&head.color) {
                    return Err("Invalid server headgear dye".into());
                }
                texture = texture / 1000 * 1000 + u32::from(head.color) * 100 + texture % 100;
            }
            let part = C3Document::parse(
                &assets.read(models.get(model).ok_or("Part model missing")?.as_str())?,
            )?;
            let track = doc
                .meshes
                .iter()
                .position(|m| m.name == attachment)
                .ok_or("Attachment missing")?;
            parts.push(Part {
                mesh: part.meshes.first().ok_or("Empty part")?.clone(),
                texture: textures
                    .get(texture)
                    .ok_or("Part texture missing")?
                    .as_str()
                    .to_owned(),
                local: Some(part.motions.first().ok_or("Part motion missing")?.clone()),
                track,
                effect: None,
            });
            if catalog == "ini/weapon.ini" {
                weapons.push(WeaponBinding {
                    item: key,
                    slot: slot.ok_or("Missing weapon slot")?,
                    socket: attachment,
                    track,
                });
                let (meshes, emitters) = effects.parts(assets, key, track, &textures)?;
                parts.extend(meshes);
                particles.extend(emitters);
            }
        }
        let timing = assets.read("ini/Action.dat")?;
        let read = |offset: usize| -> Option<u32> {
            Some(u32::from_le_bytes(
                timing.get(offset..offset + 4)?.try_into().ok()?,
            ))
        };
        let count = read(0).ok_or("Action.dat header missing")? as usize;
        if count > 1_000_000 || timing.len() < 4 + count * 20 {
            return Err("Action.dat truncated".into());
        }
        let intervals = Action::ALL.map(|action| {
            std::iter::once(action)
                .chain(action.paired_action())
                .chain(action.fallback())
                .flat_map(|action| {
                    let action = action.catalog_id();
                    [
                        body * 1_000_000 + weapon_action * 1000 + action,
                        999_000_000 + weapon_action * 1000 + action,
                        body * 1_000_000 + 999_000 + action,
                        999_999_000 + action,
                    ]
                })
                .find_map(|key| {
                    (0..count)
                        .find(|i| read(4 + i * 20 + 4) == Some(key))
                        .and_then(|i| read(4 + i * 20 + 12))
                })
                .unwrap_or(33)
                .max(5) as f32
        });
        for action in &actions {
            for part in &parts {
                if part.track >= action.motions.len() {
                    return Err("Missing attachment motion track".into());
                }
            }
        }
        let armor_kind = number("Armor")?;
        let cool = if online.is_some() || armor_kind % 10 == 9 {
            let class = profession
                .map(u32::from)
                .unwrap_or(match armor_kind / 1000 {
                    130 => 10,
                    131 => 20,
                    133 => 40,
                    134 => 100,
                    _ => 0,
                });
            let name = match class {
                10..=15 => Some("warrior"),
                20..=25 => Some("fighter"),
                40..=45 => Some("archer"),
                100..=145 | 152..=155 => Some("taoist"),
                _ => None,
            };
            if let Some(name) = name {
                Some(CoolEffect::load(
                    assets,
                    &effects,
                    &textures,
                    format!("{name}-s"),
                )?)
            } else {
                None
            }
        } else {
            None
        };
        let cool_full = cool
            .as_ref()
            .map(|c| {
                CoolEffect::load(
                    assets,
                    &effects,
                    &textures,
                    c.name.trim_end_matches("-s").to_owned(),
                )
            })
            .transpose()?;
        let flashes = super::flashes::load(assets, &effects, &textures, &weapons)
            .inspect_err(|e| eprintln!("Weapon flashes unavailable: {e}"))
            .unwrap_or_default();
        Ok(Self {
            display_scale: 1.,
            cool,
            cool_full,
            server_owned: online.is_some(),
            has_head_part: head_key != 0,
            parts,
            particles,
            weapons,
            flashes,
            actions,
            intervals,
            body_id: body,
            weapon_action,
            profession,
            name: online.map_or_else(
                || profile.first("Name").unwrap_or("dek").to_owned(),
                |w| w.name.clone(),
            ),
            guild: if online.is_some() {
                String::new()
            } else {
                profile.first("Guild").unwrap_or("").to_owned()
            },
            guild_rank: if online.is_some() {
                String::new()
            } else {
                profile.first("GuildRank").unwrap_or("").to_owned()
            },
            health: number("Health")?,
            maximum_health: number("MaximumHealth")?,
            monster_power: None,
            plain_death: false,
            body_type: 0,
            flight: Default::default(),
        })
    }
}
