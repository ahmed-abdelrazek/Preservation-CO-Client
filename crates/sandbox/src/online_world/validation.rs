use super::*;
pub fn check_snapshot(root: &Path, input: &Path) -> Result<()> {
    let (world, report) = read_snapshot(input)?;
    let progress = Progress::default();
    let (sender, receiver) = std::sync::mpsc::sync_channel(4);
    let started = std::time::Instant::now();
    let mut resident = HashSet::new();
    let mut loaded = std::thread::scope(|scope| -> Result<Loaded> {
        let world_ref = &world;
        let progress_ref = &progress;
        let worker = scope.spawn(move || {
            Loaded::prepare(root, world_ref, progress_ref, sender, [1366.0, 768.0])
                .map_err(|e| e.to_string())
        });
        let mut count = 0;
        let mut bytes = 0_usize;
        for (path, image) in receiver {
            count += 1;
            if let Some(image) = image {
                bytes += image.as_raw().len();
                resident.insert(path);
            }
        }
        let loaded = worker
            .join()
            .map_err(|_| "World preparation worker failed")?
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
        println!(
            "Prepared {count} textures ({:.1} MiB decoded) in {:.2}s; bounded four-image queue, no GPU upload",
            bytes as f64 / 1048576.0,
            started.elapsed().as_secs_f64()
        );
        Ok(loaded)
    })?;
    let reuse = Reuse {
        character: Some(loaded.character.clone()),
        textures: resident,
    };
    let (sender, receiver) = std::sync::mpsc::sync_channel(4);
    let reused_started = std::time::Instant::now();
    std::thread::scope(|scope| -> Result<()> {
        let worker = scope.spawn(|| {
            Loaded::prepare_with_reuse(
                root,
                &world,
                &Progress::default(),
                sender,
                [1366., 768.],
                reuse,
            )
            .map_err(|e| e.to_string())
        });
        let mut count = 0;
        for (_, image) in receiver {
            count += usize::from(image.is_some());
        }
        let reused = worker
            .join()
            .map_err(|_| "Reuse worker failed")?
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
        if !reused.appearance_reused || reused.audio.is_some() || count != 0 {
            return Err("Resident world replay repeated appearance/audio/texture work".into());
        }
        println!(
            "Resident snapshot replay prepared in {:.3}s, no repeated character/audio/texture decoding; CPU-only, no live transfer",
            reused_started.elapsed().as_secs_f64()
        );
        Ok(())
    })?;
    if let Some(part) = loaded.character.parts.first() {
        if let Some(effect) = &loaded.character.cool_full {
            for part in &effect.parts {
                let uv_min = [0, 1].map(|axis| {
                    part.mesh
                        .vertices
                        .iter()
                        .map(|v| {
                            if axis == 0 {
                                v.texture_coordinate.x
                            } else {
                                v.texture_coordinate.y
                            }
                        })
                        .fold(f32::INFINITY, f32::min)
                });
                let uv_max = [0, 1].map(|axis| {
                    part.mesh
                        .vertices
                        .iter()
                        .map(|v| {
                            if axis == 0 {
                                v.texture_coordinate.x
                            } else {
                                v.texture_coordinate.y
                            }
                        })
                        .fold(f32::NEG_INFINITY, f32::max)
                });
                println!(
                    "Cool atlas {} rows {} UV {:?}..{:?}",
                    part.mesh.name, part.mesh.texture_rows, uv_min, uv_max
                );
            }
        }
        let social = crate::action::Action::Social(sandbox_net::social::Social::Cool);
        if loaded
            .character
            .cool_sample(social, Some(5.), None)
            .is_some()
        {
            return Err("Online Cool effect predicted without native grant".into());
        }
        for full_set in [false, true] {
            let effect = if full_set {
                &loaded.character.cool_full
            } else {
                &loaded.character.cool
            };
            if let Some(effect) = effect {
                let echo = sandbox_net::movement::CoolEcho {
                    profession: world.character.profession,
                    full_set,
                    started: std::time::Instant::now()
                        .checked_sub(std::time::Duration::from_secs_f32(
                            effect.delay + effect.duration * 0.5,
                        ))
                        .ok_or("System clock is too young for the Cool echo check")?,
                };
                let (selected, _) = loaded
                    .character
                    .cool_sample(social, Some(5.), Some(echo))
                    .ok_or("Native Cool variant unavailable")?;
                if selected.name != effect.name {
                    return Err("Wrong native Cool variant".into());
                }
                let expired = sandbox_net::movement::CoolEcho {
                    started: std::time::Instant::now()
                        .checked_sub(std::time::Duration::from_secs_f32(
                            effect.delay + effect.duration + 1.,
                        ))
                        .ok_or("System clock is too young for the Cool echo check")?,
                    ..echo
                };
                if loaded
                    .character
                    .cool_sample(social, Some(5.), Some(expired))
                    .is_some()
                    || loaded
                        .character
                        .cool_sample(crate::action::Action::Idle, Some(5.), Some(echo))
                        .is_some()
                {
                    return Err("Native Cool burst repeats/leaks".into());
                }
            }
        }
        println!(
            "Packed Cool grants select both native variants; absent/expired/cancelled grants stay silent"
        );
        let path = part.texture.clone();
        let mut stream = crate::texture_stream::Stream::start(
            loaded
                .stream_assets
                .take()
                .ok_or("Missing scene stream reader")?,
        )?;
        stream.request(&path);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            if let Some((returned, image)) = stream.poll() {
                if returned != path || image.is_none() {
                    return Err("Background texture decode failed".into());
                }
                println!("Scene texture decoder reused the prepared reader successfully");
                break;
            }
            if std::time::Instant::now() >= deadline {
                return Err("Background texture decoder timed out".into());
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    let mut npc_count = 0;
    if let Some(npcs) = report["npcs"].as_array() {
        if npcs.len() > 512 {
            return Err("Too many snapshot NPCs".into());
        }
        let mut assets = Assets::open(root)?;
        let catalog = crate::npc::Catalog::load(&mut assets)?;
        let mut models = std::collections::HashMap::new();
        for value in npcs {
            let npc = sandbox_net::packet::NpcInfo::decode(&raw(&value["rawHex"], 276)?)?;
            if u32::from(npc.x) >= loaded.map.data.width
                || u32::from(npc.y) >= loaded.map.data.height
                || npc.lookface % 10 > 7
            {
                return Err("NPC position/facing outside the map profile".into());
            }
            let appearance = npc.lookface / 10;
            if let std::collections::hash_map::Entry::Vacant(entry) = models.entry(appearance) {
                entry.insert(catalog.model(&mut assets, appearance)?);
            }
            let model = &models[&appearance];
            for part in &model.parts {
                for time in [0.0, 0.17, 0.53, 1.1] {
                    if model
                        .vertices(part, time, npc.lookface % 10)
                        .iter()
                        .any(|(p, uv)| p.iter().chain(uv).any(|n| !n.is_finite()))
                    {
                        return Err("Nonfinite NPC skinning".into());
                    }
                }
            }
            println!(
                "NPC assets OK: {} id {} at ({},{}) appearance {}, {} mesh parts",
                model.name,
                npc.identity,
                npc.x,
                npc.y,
                appearance,
                model.parts.len()
            );
            npc_count += 1;
        }
    }
    if loaded.character.name != world.character.name
        || !loaded.character.guild.is_empty()
        || !loaded.character.guild_rank.is_empty()
        || loaded.character.maximum_health != 0
    {
        return Err("Offline profile leaked into online character".into());
    }
    for slot in [4, 5] {
        let expected = world.items.iter().find(|i| i.slot == slot).map(|i| i.kind);
        let actual = loaded
            .character
            .weapons
            .iter()
            .find(|w| {
                matches!(
                    (slot, w.slot),
                    (4, sandbox_data::weapon_action::WeaponSlot::Main)
                        | (5, sandbox_data::weapon_action::WeaponSlot::Off)
                )
            })
            .map(|w| w.item);
        if expected != actual {
            return Err("Server equipment mismatch".into());
        }
    }
    for weapon in &loaded.character.weapons {
        use sandbox_data::weapon_action::WeaponSlot;
        let socket = match (weapon.slot, weapon.item / 1000) {
            (WeaponSlot::Main, 500) => "v_l_weapon",
            (WeaponSlot::Main, _) | (WeaponSlot::Off, 1050) => "v_r_weapon",
            (WeaponSlot::Off, _) => "v_l_weapon",
        };
        if weapon.socket != socket {
            return Err("Online weapon uses the wrong visual hand".into());
        }
    }
    println!(
        "Recorded server snapshot assets OK: {} body {}, map {} at {:?}, {} items, {} equipped weapons, {npc_count} NPCs; no sockets/audio/GUI opened",
        loaded.character.name,
        loaded.character.body_id,
        loaded.map.id,
        loaded.player.cell(),
        world.items.len(),
        loaded.character.weapons.len()
    );
    Ok(())
}
