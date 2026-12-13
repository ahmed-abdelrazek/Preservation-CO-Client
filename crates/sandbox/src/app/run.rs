use super::*;
pub(crate) fn run() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mut root = None;
    let mut map_id = 1002;
    let mut body =
        sandbox_data::ini::SectionCatalog::parse(include_bytes!("../../../../character.ini"))
            .section("Character")
            .and_then(|section| section.first("Body"))
            .unwrap_or("3")
            .parse::<u32>()?;
    let mut spawn = None;
    let mut check = false;
    let mut check_creation = false;
    let mut check_login_intro = None;
    let mut experimental_unicode = false;
    let mut check_unicode = None;
    let mut check_online_world = None;
    let mut check_actor_assets = None;
    let mut check_world_ui = None;
    let mut check_online_warmup = None;
    let mut export_npc_dialog = None;
    let mut scene = false;
    let mut offline = false;
    let mut requested_online = false;
    let mut server_catalog = None;
    let mut ui_root = None;
    let mut preview_screens = None;
    let mut benchmark_ui = false;
    while let Some(arg) = args.next() {
        match arg.to_str().ok_or("Invalid argument encoding")? {
            "--assets" => {
                root = Some(PathBuf::from(
                    args.next().ok_or("--assets requires a directory")?,
                ))
            }
            "--map" => {
                map_id = args
                    .next()
                    .ok_or("--map requires an ID")?
                    .to_str()
                    .ok_or("Invalid map")?
                    .parse()?
            }
            "--body" => {
                body = args
                    .next()
                    .ok_or("--body requires 1..4")?
                    .to_str()
                    .ok_or("Invalid body")?
                    .parse()?
            }
            "--spawn" => {
                let x = args
                    .next()
                    .ok_or("--spawn requires X Y")?
                    .to_str()
                    .ok_or("Invalid X")?
                    .parse()?;
                let y = args
                    .next()
                    .ok_or("--spawn requires X Y")?
                    .to_str()
                    .ok_or("Invalid Y")?
                    .parse()?;
                spawn = Some([x, y]);
            }
            "--check-assets" => check = true,
            "--check-creation" => check_creation = true,
            "--check-login-intro" => {
                check_login_intro = Some(PathBuf::from(
                    args.next()
                        .ok_or("--check-login-intro requires a new directory")?,
                ))
            }
            "--check-actor-assets" => {
                let probe = PathBuf::from(args.next().ok_or("Missing actor probe")?);
                let output = PathBuf::from(args.next().ok_or("Missing actor output directory")?);
                check_actor_assets = Some((probe, output));
            }
            "--experimental-unicode" => experimental_unicode = true,
            "--check-unicode" => {
                check_unicode = Some(PathBuf::from(
                    args.next()
                        .ok_or("--check-unicode requires a new directory")?,
                ))
            }
            "--export-npc-dialog" => {
                export_npc_dialog = Some(PathBuf::from(
                    args.next().ok_or("Missing NPC dialog PNG destination")?,
                ));
            }
            "--check-online-world" => {
                check_online_world = Some(PathBuf::from(
                    args.next()
                        .ok_or("--check-online-world requires a private probe report")?,
                ));
            }
            "--check-world-ui" => {
                let input = PathBuf::from(
                    args.next()
                        .ok_or("--check-world-ui requires a private snapshot")?,
                );
                let output = PathBuf::from(
                    args.next()
                        .ok_or("--check-world-ui requires a new output directory")?,
                );
                check_world_ui = Some((input, output));
            }
            "--check-online-warmup" => {
                check_online_warmup = Some(PathBuf::from(
                    args.next()
                        .ok_or("--check-online-warmup requires a new private report")?,
                ));
            }
            "--scene" => scene = true,
            "--offline" => offline = true,
            "--online" => requested_online = true,
            "--server-catalog" => {
                server_catalog = Some(PathBuf::from(
                    args.next().ok_or("--server-catalog requires a file")?,
                ))
            }
            "--benchmark-ui" => benchmark_ui = true,
            "--ui-assets" => {
                ui_root = Some(PathBuf::from(
                    args.next().ok_or("--ui-assets requires a directory")?,
                ))
            }
            "--preview-screens" => {
                preview_screens = Some(PathBuf::from(
                    args.next()
                        .ok_or("--preview-screens requires a new directory")?,
                ))
            }
            "--help" | "-h" => {
                println!(
                    "Experimental text: --experimental-unicode enables Arabic shaping, bidi, fallback fonts and emoji; --check-unicode <new-directory> exports local text/NPC fixtures. Legacy server encoding remains GBK."
                );
                println!(
                    "You must supply your own Conquer Online 5065 installation.\nconquer-sandbox --assets <installation> [--online | --offline] [--server-catalog <file>] [--map 1002] [--spawn X Y] [--body 1..4] [--scene] [--ui-assets <directory>] [--preview-screens <new-directory>] [--check-assets] [--check-online-world <private-probe.json>] [--check-actor-assets <private-probe.json> <new-directory>] [--check-online-warmup <new-private-report.json>] [--check-world-ui <private-probe.json> <new-directory>]\nOnline is the default: real login, server characters/maps, movement, NPC dialogs, portals, shops, warehouse and inventory. Native moving actors and initial attacks/learned-skill casting are implemented; full multiplayer combat, spells and death/revive remain unfinished. --offline enables the independent local login/creation/world preview; --offline --scene opens Twin City directly. --check-online-world and --check-actor-assets replay private captured assets without sockets or audio. --check-online-warmup runs an explicit loopback admin/Test[PM] window/GPU startup check, without movement or grants. No bundled assets."
                );
                return Ok(());
            }
            _ => return Err("Unknown argument; use --help".into()),
        }
    }
    if offline && requested_online {
        return Err("Choose --online or --offline, not both".into());
    }
    if offline && check_online_warmup.is_some() {
        return Err("The explicit warm-up check requires online mode".into());
    }
    if scene && !offline {
        return Err(
            "--scene requires --offline; online mode never fabricates a world session".into(),
        );
    }
    if !offline && (preview_screens.is_some() || benchmark_ui) {
        return Err("Frontend preview exports/benchmarks require --offline".into());
    }
    let root = root
        .ok_or("You must supply your own 5065 installation: --assets <directory>")?
        .canonicalize()?;
    let ui_root = ui_root.unwrap_or_else(|| root.parent().unwrap_or(&root).join("ui/5065"));
    if experimental_unicode {
        unicode_text::enable(&root)?;
    }
    let mut assets = Assets::open(&root)?;
    if let Some((probe, output)) = check_actor_assets {
        return actors::check_assets(&mut assets, &probe, &output);
    }
    if let Some(directory) = check_login_intro {
        return frontend_view::export_intro(&ui_root, &mut assets, &directory);
    }
    if let Some(directory) = check_unicode {
        unicode_text::export(&directory)?;
        npc_dialog::View::export_unicode(&mut assets, &directory)?;
        frontend_view::export_unicode(&ui_root, &mut assets, &directory)?;
        return Ok(());
    }
    if let Some(path) = export_npc_dialog {
        if path.exists() {
            return Err("Use a new NPC dialog preview file".into());
        }
        let mut view = npc_dialog::View::load(&mut assets)?;
        view.replace(&mut assets,sandbox_net::dialog::Snapshot {revision:1,visible:true,text:"A native NPC dialog preview. Choices are supplied by the server, and outcomes remain server-owned.".into(),portrait:Some((1,10|(10<<16))),options:vec![(1,"Continue".into()),(255,"Goodbye".into())],..Default::default()});
        view.overlay([1024.0, 768.0])
            .ok_or("Missing NPC dialog preview")?
            .0
            .save(path)?;
        return Ok(());
    }
    if let Some(input) = check_online_world {
        return online_world::check_snapshot(&root, &input);
    }
    if let Some((input, output)) = check_world_ui {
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
        view.set_viewport([1366.0, 768.0]);
        view.update(status);
        view.panel = Some(world_ui::Panel::Equipment);
        view.prepare_portrait(&mut assets, &character);
        view.panel = None;
        view.export(&output, &character)?;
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
        return Ok(());
    }
    if check_creation {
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
                if !character.parts.iter().any(|p| p.effect.is_some())
                    && character.particles.is_empty()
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
        return Ok(());
    }
    let map = map::Map::load(&mut assets, map_id)?;
    let character = character::Character::load(&mut assets, body)?;
    let spawn = spawn.or(if map_id == 1002 {
        Some([430, 380])
    } else {
        None
    });
    let player = movement::Player::new(&map, spawn, character.step_durations())?;
    let frontend_audio = frontend_audio::FrontendAudio::load(&mut assets)?;
    let world_audio = world_audio::WorldAudio::load(&mut assets)?;
    let mut audio = match audio::MovementAudio::load(&mut assets, &character) {
        Ok(audio) => Some(audio),
        Err(error) if check => return Err(error),
        Err(error) => {
            eprintln!("Audio unavailable: {error}");
            None
        }
    };
    if check {
        if let Some(audio) = &audio {
            audio.check()?;
        }
        for part in &character.parts {
            assets.image(&part.texture)?;
        }
        validation::movement(&map, &character, player.cell())?;
        if let Some(minimap) = minimap::Minimap::load(&mut assets, map.id)? {
            let center = map.project(player.position);
            let quads = minimap.quads(
                &map,
                player.position,
                [center[0] - 683.0, center[1] - 384.0],
                [1366.0, 768.0],
            );
            if quads.len() != 4 {
                return Err("Minimap crop/hero/control check failed".into());
            }
            println!("Minimap OK: original assets, projected hero, crop and controls");
        }
        println!(
            "Assets OK: map {map_id}, {}x{}, {} sprites; character dek at {:?}",
            map.data.width,
            map.data.height,
            map.sprites.len(),
            player.cell()
        );
        return Ok(());
    }
    let catalog_bytes = if let Some(path) = server_catalog {
        std::fs::read(path)?
    } else if offline {
        assets.read("Server.dat")?
    } else {
        let path = root
            .parent()
            .and_then(|p| p.parent())
            .ok_or("Cannot locate the repository online catalog; use --server-catalog")?
            .join("server/Server.dat");
        std::fs::read(path)?
    };
    let mut catalog = sandbox_data::servers::ServerCatalog::parse(&catalog_bytes)?;
    let mut front_view = frontend_view::View::new(&ui_root, &mut assets)?;
    if !scene && check_online_warmup.is_none() && preview_screens.is_none() && !benchmark_ui {
        front_view.prepare_intro()?;
    }
    for group in &mut catalog.groups {
        if let Some(name) = front_view.labels.get(&group.movie) {
            group.name = name.clone();
        }
    }
    let mut front = frontend::Frontend::new(catalog, scene);
    front.online = !offline;
    if !scene && check_online_warmup.is_none() && preview_screens.is_none() && !benchmark_ui {
        front.begin_intro();
    }
    let profile_path = ui_root.join(if offline {
        "account-history.json"
    } else {
        "online-account-history.json"
    });
    if preview_screens.is_none() && !benchmark_ui {
        match account_history::read(&profile_path) {
            Ok(names) => front.history = names,
            Err(_) => front.error = Some("Saved account history could not be read.".into()),
        }
    }
    if benchmark_ui {
        frontend_view::benchmark(&mut front_view, &mut front)?;
        return Ok(());
    }
    if let Some(output) = preview_screens {
        let normal = cursors::ani(&assets.read("data/Cursor/Normal.ani")?)?;
        let button = cursors::cur(&assets.read("data/Cursor/Button.cur")?)?;
        println!(
            "Validated {} native cursor frames and button cursor {}x{}",
            normal.frames.len(),
            button.width,
            button.height
        );
        if output.exists() {
            return Err("Choose a new preview screenshot directory".into());
        }
        std::fs::create_dir_all(&output)?;
        let first = &normal.frames[0];
        image::save_buffer(
            output.join("cursor-normal.png"),
            &first.rgba,
            u32::from(first.width),
            u32::from(first.height),
            image::ColorType::Rgba8,
        )?;
        image::save_buffer(
            output.join("cursor-button.png"),
            &button.rgba,
            u32::from(button.width),
            u32::from(button.height),
            image::ColorType::Rgba8,
        )?;
        front_view
            .render(&front, Duration::ZERO)
            .0
            .save(output.join("login.png"))?;
        front_view
            .render(&front, Duration::from_millis(500))
            .0
            .save(output.join("login-group-transition.png"))?;
        front.hover = Some(frontend::Action::Group(1));
        front.edited();
        front_view
            .render(&front, Duration::from_millis(750))
            .0
            .save(output.join("group-hover.png"))?;
        for (index, name) in [
            (9, "group-hover-second-column.png"),
            (7, "group-hover-bottom.png"),
        ] {
            if front.catalog.groups.len() > index {
                front.hover = Some(frontend::Action::Group(index));
                front.edited();
                front_view
                    .render(&front, Duration::from_millis(750))
                    .0
                    .save(output.join(name))?;
            }
        }
        front.hover = None;
        front.apply(frontend::Action::Server(1), Duration::from_millis(1000));
        front_view.render(&front, Duration::from_millis(1000));
        front_view
            .render(&front, Duration::from_millis(1500))
            .0
            .save(output.join("server-selection.png"))?;
        front.hover = Some(frontend::Action::Server(2));
        front.edited();
        front_view.render(&front, Duration::from_millis(1500));
        front_view
            .render(&front, Duration::from_millis(1650))
            .0
            .save(output.join("server-hover.png"))?;
        front.hover = None;
        front.account.insert("preview");
        front.password.insert("preview");
        front.enter(Duration::ZERO);
        front_view
            .render(&front, Duration::from_millis(1750))
            .0
            .save(output.join("loading-login.png"))?;
        // Exercise the rendered lettering with stationary online progress,
        // including the UI cache and original bitmap crops, without sockets.
        front.online = true;
        front.online_progress = Some((0.75, "Internal fixture only".into()));
        front.edited();
        let mut previous: Option<image::RgbaImage> = None;
        for (index, ms) in [0, 334, 667, 1000].into_iter().enumerate() {
            let image = front_view.render(&front, Duration::from_millis(ms)).0;
            if previous
                .as_ref()
                .is_some_and(|p| p.as_raw() == image.as_raw())
            {
                return Err("Loading lettering froze at stationary progress".into());
            }
            image.save(output.join(format!("loading-wait-{index}.png")))?;
            previous = Some(image.clone());
        }
        front.online = false;
        front.online_progress = None;
        front.edited();
        front.update(frontend::LOADING_TIME, true);
        front_view
            .render(&front, frontend::LOADING_TIME)
            .0
            .save(output.join("class.png"))?;
        front.apply(frontend::Action::Next, frontend::LOADING_TIME);
        front.name.insert("PreviewHero");
        front_view
            .render(&front, frontend::LOADING_TIME)
            .0
            .save(output.join("details.png"))?;
        front.apply(frontend::Action::Create, frontend::LOADING_TIME);
        front_view
            .render(&front, frontend::LOADING_TIME)
            .0
            .save(output.join("confirm.png"))?;
        front.enter(frontend::LOADING_TIME);
        front_view
            .render(&front, Duration::from_millis(5250))
            .0
            .save(output.join("loading-world.png"))?;
        front.return_login();
        front.history = vec!["PreviewOne".into(), "PreviewTwo".into()];
        front.history_open = true;
        front.edited();
        front_view
            .render(&front, Duration::from_secs(8))
            .0
            .save(output.join("account-history.png"))?;
        front.apply(
            frontend::Action::Link(frontend::Link::Help),
            Duration::from_secs(9),
        );
        front_view
            .render(&front, Duration::from_secs(9))
            .0
            .save(output.join("help-notice.png"))?;
        front.notice = None;
        front.page = frontend::Page::Class;
        front.hover = Some(frontend::Action::Card(4));
        front.edited();
        front_view.render(&front, Duration::from_secs(10));
        front_view
            .render(&front, Duration::from_millis(10400))
            .0
            .save(output.join("class-hover.png"))?;
        front.apply(frontend::Action::Card(4), Duration::from_secs(11));
        front.hover = None;
        front_view.render(&front, Duration::from_secs(11));
        front_view
            .render(&front, Duration::from_millis(11300))
            .0
            .save(output.join("class-selection-effect.png"))?;
        front_view.set_viewport([1366.0, 768.0]);
        front.edited();
        front_view
            .render(&front, Duration::from_secs(12))
            .0
            .save(output.join("class-wide.png"))?;
        front.page = frontend::Page::Details;
        front.edited();
        front_view
            .render(&front, Duration::from_secs(13))
            .0
            .save(output.join("details-wide.png"))?;
        front.return_login();
        front.hover = Some(frontend::Action::Remember);
        front.pointer = [800.0, 660.0];
        front_view.render(&front, Duration::from_secs(14));
        front_view
            .render(&front, Duration::from_millis(14400))
            .0
            .save(output.join("login-wide-tooltip.png"))?;
        front_view.set_viewport([1024.0, 768.0]);
        front.hover = None;
        front.password = frontend::Input::default();
        front.apply(frontend::Action::Login, Duration::from_secs(15));
        front_view
            .render(&front, Duration::from_secs(15))
            .0
            .save(output.join("login-error-dialog.png"))?;
        front.apply(frontend::Action::Dismiss, Duration::from_secs(15));
        front.apply(frontend::Action::Remember, Duration::from_secs(16));
        front_view
            .render(&front, Duration::from_secs(16))
            .0
            .save(output.join("remember-confirmation.png"))?;
        front.apply(frontend::Action::DialogCancel, Duration::from_secs(16));
        front.apply(frontend::Action::ClearAccount, Duration::from_secs(17));
        front_view
            .render(&front, Duration::from_secs(17))
            .0
            .save(output.join("clear-confirmation.png"))?;
        front.apply(frontend::Action::DialogCancel, Duration::from_secs(17));
        front.apply(frontend::Action::Exit, Duration::from_secs(18));
        front_view
            .render(&front, Duration::from_secs(18))
            .0
            .save(output.join("exit-confirmation.png"))?;
        front.apply(frontend::Action::DialogCancel, Duration::from_secs(18));
        front.page = frontend::Page::World;
        front.escape(Duration::from_secs(18));
        let mut dialog = world_dialog::View::load(&mut assets)?;
        dialog
            .render(&front)
            .expect("world exit panel")
            .0
            .save(output.join("world-exit-dialog.png"))?;
        front.apply(frontend::Action::OfflineTraining, Duration::from_secs(18));
        dialog
            .render(&front)
            .expect("offline training notice")
            .0
            .save(output.join("world-offline-notice.png"))?;
        front.escape(Duration::from_secs(18));
        front.page = frontend::Page::Details;
        front.focus = frontend::Field::Name;
        front.name = frontend::Input::default();
        front.apply(frontend::Action::Create, Duration::from_secs(19));
        front_view
            .render(&front, Duration::from_secs(19))
            .0
            .save(output.join("creation-error-dialog.png"))?;
        front_view.set_viewport([600.0, 900.0]);
        front.revision += 1;
        front_view
            .render(&front, Duration::from_secs(20))
            .0
            .save(output.join("creation-error-tall.png"))?;
        println!("Saved preview and interaction screens; no network or database changes.");
        return Ok(());
    }
    if let Some(audio) = &mut audio {
        audio.open_device();
    }
    let previous_pose = player.pose();
    let initial_spawn = player.cell();
    let region_tracker = region_banner::Tracker::load(&mut assets).unwrap_or_default();
    let mut app = App {
        appearance_revision: None,
        appearance_job: None,
        world_ui: world_ui::View::load(&mut assets, ui_root.join("settings.json"))?,
        warmup_check: None,
        world_dialog: world_dialog::View::load(&mut assets)?,
        npc_dialog: npc_dialog::View::load(&mut assets)?,
        scale: 1.0,
        npc_pressed: None,
        interaction_since: Instant::now(),
        front,
        front_view,
        front_started: Instant::now(),
        session: None,
        ui_pressed: None,
        profile_path,
        cursors: None,
        asset_root: root,
        character_job: None,
        world_job: None,
        world_progress: None,
        world_textures: None,
        world_ready: false,
        world_transfer: false,
        transfer_view: Default::default(),
        transfer_presented: false,
        world_started: None,
        texture_floor: 0,
        world_handoff: None,
        npcs: npc::Scene::default(),
        initial_spawn,
        assets,
        map,
        character,
        player,
        audio,
        frontend_audio,
        world_audio,
        window: None,
        renderer: None,
        cursor: [0.0; 2],
        last: Instant::now(),
        clock: Default::default(),
        previous_pose,
        focused: true,
        npc_hover: false,
        fps_limit: None,
        next_redraw: Instant::now(),
        frame_stats_since: Instant::now(),
        frame_stats_count: 0,
        world_fps: None,
        error: None,
        modifiers: Default::default(),
        held: false,
        queued_jump: None,
        online_goal: None,
        pending_pickup: None,
        pending_attack: None,
        movement_epoch: 0,
        auto_path: None,
        autorun_started: None,
        autorun_end: None,
        region_tracker,
    };
    if let Some(output) = check_online_warmup {
        app.warmup_check = Some(warmup_check::Check::new(output, &app.asset_root)?);
        app.front.page =
            frontend::Page::Loading(frontend::Destination::World, app.front_started.elapsed());
        app.front.online_phase = Some(sandbox_net::session::Phase::ConnectingAccount);
        app.front.edited();
        app.session = Some(sandbox_net::session::Session::start(
            app.asset_root.join("Conquer.exe"),
            sandbox_net::session::Login::new(
                "127.0.0.1:9958".parse()?,
                Some("127.0.0.1:5816".parse()?),
                "Lab5065",
                "admin",
                "admin",
            )?,
        )?);
    }
    EventLoop::new()?.run_app(&mut app)?;
    if let Some(error) = app.error {
        return Err(error.into());
    }
    Ok(())
}
