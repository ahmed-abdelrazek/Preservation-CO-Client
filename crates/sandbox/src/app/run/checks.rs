use super::*;
pub(super) fn world(
    mut assets: Assets,
    root: &std::path::Path,
    input: PathBuf,
    output: PathBuf,
) -> Result<()> {
    let (world, _) = online_world::read_snapshot(&input)?;
    let character = character::Character::load_online(&mut assets, &world)?;
    let mut state = sandbox_net::state::State::default();
    state.initialize(world.character)?;
    for item in world.items {
        state.item(item)?;
    }
    let captured: serde_json::Value = serde_json::from_slice(&std::fs::read(&input)?)?;
    if let Some(skills) = captured["skills"].as_array() {
        if skills.len() > 256 {
            return Err("Too many captured skills".into());
        }
        for skill in skills {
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
    }
    let status = state.snapshot().ok_or("Missing UI snapshot")?;
    let mut view = world_ui::View::load(&mut assets, root.join("nonpersistent-ui-check.json"))?;
    view.catalog
        .prepare_colored(&mut assets, status.items.iter().map(|i| (i.kind, i.color)));
    let shop_items = view
        .catalog
        .shops
        .get(&3)
        .map(|s| s.items.clone())
        .unwrap_or_default();
    view.catalog.prepare(&mut assets, shop_items);
    view.catalog.prepare(&mut assets, [480239, 700003, 700013]);
    view.set_viewport([1366.0, 768.0]);
    view.update(status);
    view.panel = Some(world_ui::Panel::Equipment);
    view.prepare_portrait(&mut assets, &character);
    view.panel = None;
    view.export(&output, &character)?;
    crate::world_dialog::training::check(&mut assets, &output)?;
    crate::renderer::player_labels::export_titles(&mut assets, &output)?;

    view.export_input_checks(&output, &character)?;
    view.export_interaction_checks(&output, &character)?;
    view.export_hotbar_checks(&mut assets, &output, &character)?;
    view.export_skill_checks(&output, &character)?;
    std::fs::write(
        output.join("combat-audio.json"),
        serde_json::to_vec_pretty(&audio::Prepared::load(&mut assets, &character)?.report())?,
    )?;
    view.export_shop_checks(&mut assets, &output, &character)?;
    if unicode_text::enabled() {
        view.export_unicode(&character, &output)?;
    }
    npc_dialog::View::export_checks(&mut assets, &output)?;
    let sample = world_info::line(
        "Lab5065",
        Some([422, 370]),
        Some(47),
        Some(20),
        Some(sandbox_net::telemetry::Calendar {
            year: 1969,
            month: 12,
            day: 31,
            hour: 16,
            minute: 42,
            second: 0,
            weekday: 3,
        }),
    );
    labels::status_banner(&sample)?.save(output.join("world-info-synthetic.png"))?;
    let mut transfer = transfer_view::View::default();
    for size in [[1024, 768], [1366, 768]] {
        transfer
            .render(size)?
            .0
            .save(output.join(format!("map-transfer-{}x{}.png", size[0], size[1])))?;
    }
    let mut map_effects = Vec::new();
    for id in [1002, 1036] {
        let map = map::Map::load(&mut assets, id)?;
        let effects = world_effects::load(&mut assets, &map.data)?;
        let directory = output.join(format!("map-effects-{id}"));
        std::fs::create_dir(&directory)?;
        if let Some(effect) = effects.first() {
            effect.model.export(&mut assets, &directory)?;
        }
        map_effects.push(serde_json::json!({"map":id,"source":"native DMap portal records, Conquer.exe 0x48cc76","effects":effects.iter().map(|e|serde_json::json!({"name":e.model.name,"position":e.position,"textures":e.model.textures().collect::<Vec<_>>()})).collect::<Vec<_>>()}));
    }
    std::fs::write(
        output.join("map-effects.json"),
        serde_json::to_vec_pretty(&map_effects)?,
    )?;
    paperdoll::export_cool(&mut assets, &character, &output)?;
    actors::export_pickup(&mut assets, &character, &output)?;
    cursors::export_pickup(&mut assets, &output)?;
    if let Some(status) = &view.status {
        std::fs::write(
            output.join("item-display-coverage.json"),
            serde_json::to_vec_pretty(&view.catalog.display_report(&status.items))?,
        )?;
    }
    paperdoll::export(&mut assets, &character, &output)?;
    let music = world_audio::WorldAudio::load(&mut assets)?.check(&mut assets)?;
    std::fs::write(
        output.join("regional-music.json"),
        serde_json::to_vec_pretty(&music)?,
    )?;
    let icon_bytes = native_icon::extract(&assets.read("Conquer.exe")?)?;
    if GAME_ICON != icon_bytes {
        return Err("Compiled window icon differs from the original".into());
    }
    let icon = cursors::cur(&icon_bytes)?;
    let taskbar = cursors::cur(&native_icon::for_size(&icon_bytes, 32)?)?;
    image::save_buffer(
        output.join("original-taskbar-icon.png"),
        &taskbar.rgba,
        u32::from(taskbar.width),
        u32::from(taskbar.height),
        image::ColorType::Rgba8,
    )?;
    image::save_buffer(
        output.join("original-icon.png"),
        &icon.rgba,
        u32::from(icon.width),
        u32::from(icon.height),
        image::ColorType::Rgba8,
    )?;
    #[cfg(target_os = "windows")]
    {
        let linked = native_icon::extract(&std::fs::read(std::env::current_exe()?)?)?;
        if linked != icon_bytes {
            return Err("Linked executable icon differs from the original".into());
        }
        println!("Linked executable icon matches the original resource");
    }
    println!("World UI exported without sockets, audio or GPU");
    Ok(())
}
pub(super) fn creation(mut assets: Assets) -> Result<()> {
    for profession in [100, 10, 40, 20] {
        for body in 1..=4 {
            let character = character::Character::load_preview(&mut assets, body, profession)?;
            validation::weapon_hands(&character)?;
            for path in character.textures() {
                assets.image(path)?;
            }
            paperdoll::check(&character)?;
            for part in &character.parts {
                assets.image(&part.texture)?;
                for action in Action::ALL {
                    for time in [0.0, 0.17, 0.53, 1.1] {
                        let vertices = character.vertices(part, time, action, 0.7, Some(0.5));
                        if vertices
                            .iter()
                            .any(|(p, uv)| p.iter().chain(uv).any(|v| !v.is_finite()))
                            || !part.opacity(time).is_finite()
                        {
                            return Err("Non-finite character/effect animation".into());
                        }
                    }
                }
            }
            for effect in &character.particles {
                assets.image(&effect.texture)?;
                for action in Action::ALL {
                    for time in [0.0, 0.17, 0.53, 1.1] {
                        if character
                            .particle_vertices(effect, time, action, 0.7, Some(0.5))
                            .iter()
                            .any(|(p, uv, alpha)| {
                                p.iter()
                                    .chain(uv)
                                    .chain(std::iter::once(alpha))
                                    .any(|v| !v.is_finite())
                            })
                        {
                            return Err("Non-finite weapon particle animation".into());
                        }
                    }
                }
            }
            if !character.parts.iter().any(|p| p.effect.is_some()) && character.particles.is_empty()
            {
                return Err("Selected class has no Super weapon effect".into());
            }
            audio::MovementAudio::load(&mut assets, &character)?.check()?;
            println!(
                "Creation OK: {} body {} weapon action {} parts {}",
                character.profession_name(),
                body,
                character.weapon_action,
                character.parts.len()
            );
        }
    }
    Ok(())
}
