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
    let mut modern = false;
    let mut websocket = false;
    let mut tls_ca = None;
    let mut check_unicode = None;
    let mut check_online_world = None;
    let mut check_actor_assets = None;
    let mut check_world_ui = None;
    let mut check_online_warmup = None;
    let mut export_npc_dialog = None;
    let mut scene = false;
    let mut offline = false;
    let mut offline_snapshot = None;
    let mut custom_scene = false;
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
                custom_scene = true;
                map_id = args
                    .next()
                    .ok_or("--map requires an ID")?
                    .to_str()
                    .ok_or("Invalid map")?
                    .parse()?
            }
            "--body" => {
                custom_scene = true;
                body = args
                    .next()
                    .ok_or("--body requires 1..4")?
                    .to_str()
                    .ok_or("Invalid body")?
                    .parse()?
            }
            "--spawn" => {
                custom_scene = true;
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
            "--modern" => modern = true,
            "--websocket" => websocket = true,
            "--tls-ca" => {
                tls_ca = Some(PathBuf::from(
                    args.next().ok_or("--tls-ca requires a PEM file path")?,
                ))
            }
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
            "--offline-snapshot" => {
                offline_snapshot = Some(PathBuf::from(
                    args.next()
                        .ok_or("--offline-snapshot requires a capture file")?,
                ));
                scene = true;
            }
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
                    "Modern mode: --modern enables TLS 1.3 transport (with optional --websocket and --tls-ca <ca.pem>), UTF-8 wire text, and full Unicode/emoji presentation; --check-unicode <new-directory> exports local text/NPC fixtures."
                );
                println!(
                    "You must supply your own Conquer Online 5065 installation.\nconquer-sandbox [--assets <installation>] [--online | --offline [--offline-snapshot PROBE.json]] [--modern [--websocket] [--tls-ca <ca.pem>]] [--server-catalog <file>] [--map 1002] [--spawn X Y] [--body 1..4] [--scene] [--ui-assets <directory>] [--preview-screens <new-directory>] [--check-assets] [--check-online-world <private-probe.json>] [--check-actor-assets <private-probe.json> <new-directory>] [--check-online-warmup <new-private-report.json>] [--check-world-ui <private-probe.json> <new-directory>]\nOmitting --assets loads game files from the executable's directory. Online is the default: real login, server characters/maps, movement, NPC dialogs, portals, shops, warehouse and inventory. Native moving actors and initial attacks/learned-skill casting are implemented; full multiplayer combat, spells and death/revive remain unfinished. --offline enables the independent local login/creation/world preview; --offline --scene opens Twin City directly. --offline --offline-snapshot opens a captured character locally without a connection. --check-online-world and --check-actor-assets replay private captured assets without sockets or audio. --check-online-warmup runs an explicit loopback admin/Test[PM] window/GPU startup check, without movement or grants. No bundled assets."
                );
                return Ok(());
            }
            _ => return Err("Unknown argument; use --help".into()),
        }
    }
    if offline && requested_online {
        return Err("Choose --online or --offline, not both".into());
    }
    if offline_snapshot.is_some() && (!offline || custom_scene) {
        return Err(
            "--offline-snapshot requires --offline and supplies its own map, spawn and body".into(),
        );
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
    if tls_ca.is_some() && !modern {
        return Err("--tls-ca requires --modern".into());
    }
    if websocket && !modern {
        return Err("--websocket requires --modern".into());
    }
    let profile = if modern {
        let mut tls = match tls_ca.as_deref() {
            Some(path) => sandbox_net::profile::TlsConfig::from_ca_file(path)?,
            None => {
                let tls = sandbox_net::profile::TlsConfig::default();
                sandbox_net::tls::client_config(&tls)?;
                tls
            }
        };
        tls.websocket = websocket;
        sandbox_net::profile::Profile::Modern(tls)
    } else {
        sandbox_net::profile::Profile::Legacy
    };
    let exe = std::env::current_exe().ok();
    let root = resolve_assets_root(root, exe.as_deref())?.canonicalize()?;
    let ui_root = resolve_ui_root(ui_root, &root);
    if modern {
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
        #[cfg(feature = "dev-checks")]
        {
            return checks::world(assets, &root, input, output);
        }
        #[cfg(not(feature = "dev-checks"))]
        {
            let _ = (input, output);
            return Err("--check-world-ui requires the dev-checks feature".into());
        }
    }
    if check_creation {
        return checks::creation(assets);
    }
    let capture = offline_snapshot
        .as_deref()
        .map(online_world::read_snapshot)
        .transpose()?;
    let mut portrait_character = None;
    let mut character = if let Some((world, _)) = &capture {
        map_id = world.location.map;
        spawn = Some([world.location.x.into(), world.location.y.into()]);
        if sandbox_net::actors::is_ghost(world.character.lookface, 0) {
            portrait_character = Some(character::Character::load_online_human(&mut assets, world)?);
        }
        character::Character::load_online(&mut assets, world)?
    } else {
        character::Character::load(&mut assets, body)?
    };
    let map = map::Map::load(&mut assets, map_id)?;
    let spawn = spawn.or(if map_id == 1002 {
        Some([430, 380])
    } else {
        None
    });
    let mut player = movement::Player::new(&map, spawn, character.step_durations())?;
    let mut captured_ui = None;
    let mut npcs = npc::Scene::default();
    if let Some((world, report)) = capture {
        npcs.local_identity = world.character.identity;
        npcs.replace(online_world::captured_entities(
            &report,
            npcs.local_identity,
            map.data.width,
            map.data.height,
        )?);
        player.facing = -(f32::from(world.location.facing) + 1.0) * std::f32::consts::FRAC_PI_4;
        // Shortcut, chat and saved-name files are siblings of the preferences.
        let profile = ui_root.join("offline-snapshots");
        if !check {
            std::fs::create_dir_all(&profile)?;
        }
        let mut view = world_ui::View::load(&mut assets, profile.join("settings.json"))?;
        apply_capture(&mut view, &mut assets, world, &report)?;
        character.maximum_health = view.maximum_health().unwrap_or(0).min(u32::MAX as u64) as u32;
        captured_ui = Some(view);
    }
    if offline && (scene || check) && map.id == 1002 {
        let cache = ui_root.join("offline-town.json");
        if cache.is_file() {
            town::populate(&cache, &map, &mut npcs)?;
            if check {
                town::check_models(&mut assets, &npcs)?;
            }
        }
    }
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
        if captured_ui.is_none() {
            return Ok(());
        }
    }
    let catalog_bytes = if let Some(path) = server_catalog {
        std::fs::read(path)?
    } else if offline {
        assets.read("Server.dat")?
    } else if let Some(path) = resolve_online_catalog(&root) {
        std::fs::read(path)?
    } else {
        assets.read("Server.dat")?
    };
    let mut catalog = sandbox_data::servers::ServerCatalog::parse_with_encoding(
        &catalog_bytes,
        profile.is_modern(),
    )?;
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
    front.profile = profile;
    if !scene && check_online_warmup.is_none() && preview_screens.is_none() && !benchmark_ui {
        front.begin_intro();
    }
    let profile_path = ui_root.join(if offline {
        "account-history.json"
    } else {
        "online-account-history.json"
    });
    if !check && preview_screens.is_none() && !benchmark_ui {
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
        return previews::screens(assets, front_view, front, output);
    }
    if !check && let Some(audio) = &mut audio {
        audio.open_device();
    }
    let previous_pose = player.pose();
    let initial_spawn = player.cell();
    let region_tracker = region_banner::Tracker::load(&mut assets).unwrap_or_default();
    let mut app = App {
        human_look: None,
        appearance_revision: None,
        appearance_job: None,
        #[cfg(unix)]
        clipboard: Default::default(),
        world_ui: match captured_ui {
            Some(view) => view,
            None => world_ui::View::load(&mut assets, ui_root.join("settings.json"))?,
        },
        warmup_check: None,
        world_dialog: world_dialog::View::load(&mut assets)?,
        npc_dialog: npc_dialog::View::load(&mut assets)?,
        scale: 1.0,
        npc_pressed: None,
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
        world_ready: scene,
        world_transfer: false,
        transfer_view: Default::default(),
        transfer_presented: false,
        world_started: None,
        texture_floor: 0,
        world_handoff: None,
        npcs,
        initial_spawn,
        assets,
        map,
        character,
        portrait_character,
        player,
        pre_ghost_running: None,
        audio,
        fireworks: Default::default(),
        sky: Default::default(),
        frontend_audio,
        world_audio,
        window: None,
        renderer: None,
        cursor: [0.0; 2],
        last: Instant::now(),
        clock: Default::default(),
        previous_pose,
        focused: true,
        next_redraw: Instant::now(),
        frame_stats: FrameStats::new(Instant::now()),
        error: None,
        modifiers: Default::default(),
        held: false,
        queued_jump: None,
        spell_stun_until: None,
        online_goal: None,
        pending_pickup: None,
        pending_booth: None,
        pending_attack: None,
        preview_repeat: false,
        last_npc_id: None,
        movement_epoch: 0,
        auto_path: None,
        autorun_started: None,
        autorun_end: None,
        region_tracker,
    };
    app.world_ui.text_encoding = app.front.profile.text_encoding();
    if check {
        return app.check_preview_combat();
    }
    if let Some(output) = check_online_warmup {
        app.warmup_check = Some(warmup_check::Check::new(output, &app.asset_root)?);
        app.front.page =
            frontend::Page::Loading(frontend::Destination::World, app.front_started.elapsed());
        app.front.online_phase = Some(sandbox_net::session::Phase::ConnectingAccount);
        app.front.edited();
        app.session = Some(sandbox_net::session::Session::start(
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
fn apply_capture(
    view: &mut world_ui::View,
    assets: &mut Assets,
    world: sandbox_net::packet::World,
    report: &serde_json::Value,
) -> Result<()> {
    let status = online_world::captured_status(world, report)?;
    view.catalog.prepare_colored(
        assets,
        status.items.iter().map(|i| (i.kind, i.color)).chain(
            status
                .items
                .iter()
                .flat_map(|i| i.raw[24..26].iter().copied())
                .filter(|code| !matches!(code, 0 | 255))
                .map(|code| (700_000 + u32::from(code), 3)),
        ),
    );
    view.update(status);
    Ok(())
}

fn resolve_assets_root(
    explicit: Option<PathBuf>,
    exe: Option<&std::path::Path>,
) -> Result<PathBuf> {
    if let Some(path) = explicit {
        return Ok(path);
    }
    exe.and_then(std::path::Path::parent)
        .map(std::path::Path::to_path_buf)
        .ok_or_else(|| {
            "Cannot locate game client directory next to executable; pass --assets <directory>"
                .into()
        })
}

fn resolve_ui_root(explicit: Option<PathBuf>, root: &std::path::Path) -> PathBuf {
    if let Some(path) = explicit {
        return path;
    }
    if let Some(parent) = root.parent() {
        let sibling = parent.join("ui/5065");
        if sibling.is_dir()
            || parent
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("assets"))
        {
            return sibling;
        }
    }
    root.join("ui/5065")
}

fn resolve_online_catalog(root: &std::path::Path) -> Option<PathBuf> {
    let candidate = root.parent()?.parent()?.join("server/Server.dat");
    candidate.is_file().then_some(candidate)
}

mod checks;
mod previews;
pub(super) mod town;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn resolve_assets_root_uses_explicit_or_exe_directory() {
        let explicit = PathBuf::from("custom/assets");
        assert_eq!(
            resolve_assets_root(Some(explicit.clone()), Some(Path::new("bin/game.exe"))).unwrap(),
            explicit
        );
        assert_eq!(
            resolve_assets_root(None, Some(Path::new("game-dir/conquer-sandbox.exe"))).unwrap(),
            Path::new("game-dir")
        );
        assert!(resolve_assets_root(None, None).is_err());
    }

    #[test]
    fn resolve_ui_root_supports_repo_and_standalone_layouts() {
        assert_eq!(
            resolve_ui_root(None, Path::new("repo/assets/5065")),
            Path::new("repo/assets/ui/5065")
        );
        assert_eq!(
            resolve_ui_root(None, Path::new("C:/Games/Conquer5065")),
            Path::new("C:/Games/Conquer5065/ui/5065")
        );
        assert_eq!(
            resolve_ui_root(
                Some(PathBuf::from("custom-ui")),
                Path::new("repo/assets/5065")
            ),
            Path::new("custom-ui")
        );
    }

    #[test]
    fn resolve_online_catalog_returns_none_for_standalone_folder() {
        let standalone = std::env::temp_dir().join("preservation-co-standalone-no-server-dat");
        assert_eq!(resolve_online_catalog(&standalone), None);
    }
}
