use super::*;

// A stalled UI can outlast the worker's bounded retry for its final error.
// Only an empty, still-connected channel means "try again next frame".
fn next_event(
    events: &std::sync::mpsc::Receiver<sandbox_net::session::Event>,
) -> Option<sandbox_net::session::Event> {
    use std::sync::mpsc::TryRecvError;
    match events.try_recv() {
        Ok(event) => Some(event),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(sandbox_net::session::Event::Failed(
            "Connection lost. Please login again.".into(),
        )),
    }
}

impl App {
    pub(super) fn local_flags(&self) -> u64 {
        self.world_ui
            .status
            .as_ref()
            .and_then(|s| s.attributes.get(&26).copied())
            .unwrap_or(0)
    }
    pub(super) fn is_dead(&self) -> bool {
        self.local_flags() & 0x20 != 0 || self.is_ghost()
    }
    pub(super) fn is_ghost(&self) -> bool {
        self.world_ui
            .status
            .as_ref()
            .is_some_and(sandbox_net::state::Snapshot::is_ghost)
    }
    /// The minimap image lets the scene beneath it receive pointer input.
    pub(super) fn pointer_in_world(&self) -> bool {
        (self.front.online || self.snapshot_preview())
            && self.world_ready
            && self.scene_under_cursor()
    }
    pub(super) fn scene_under_cursor(&self) -> bool {
        !self.world_ui.pointer_captured() && self.world_surface_under_cursor()
    }
    // Keep inventory drops off the minimap, even when its image passes clicks.
    pub(super) fn drop_surface_under_cursor(&self) -> bool {
        self.world_surface_under_cursor()
            && self
                .renderer
                .as_ref()
                .is_some_and(|r| !r.minimap_contains(self.cursor))
    }
    fn world_surface_under_cursor(&self) -> bool {
        let viewport = self.viewport();
        self.focused
            && !self.world_transfer
            && self.front.page == frontend::Page::World
            && !self.front.has_modal()
            && !self.world_ui.modal()
            && self.npc_pressed.is_none()
            && crate::scene_zoom::inside_view(self.cursor, viewport)
            && !self.world_ui.contains(self.cursor, viewport)
            && !self.npc_dialog.contains(self.cursor, viewport)
            && self
                .renderer
                .as_ref()
                .is_some_and(|r| !r.minimap_captured() && !r.minimap_button_at(self.cursor))
    }
    pub(super) fn poll_network(&mut self) {
        for _ in 0..16 {
            let Some(event) = self.session.as_ref().and_then(|s| next_event(&s.events)) else {
                break;
            };
            match event {
                sandbox_net::session::Event::Phase(phase) => {
                    self.front.online_phase = Some(phase);
                    self.front.revision = self.front.revision.wrapping_add(1);
                }
                sandbox_net::session::Event::Character(character) => {
                    if self.warmup_check.is_some() && character.name != "Test[PM]" {
                        self.online_load_failed(
                            "Warm-up check expected the private Test[PM] fixture".into(),
                        );
                        return;
                    }
                    eprintln!(
                        "Received character {} (level {})",
                        character.name, character.level
                    );
                    self.front.revision = self.front.revision.wrapping_add(1);
                }
                sandbox_net::session::Event::CreationRequired => {
                    self.front.page = frontend::Page::Class;
                    self.front.online_phase = None;
                    self.front.online_progress = None;
                    self.front.edited();
                }
                sandbox_net::session::Event::CreationRejected(error) => {
                    self.front.creation_rejected(error);
                }
                sandbox_net::session::Event::CreationAccepted => {
                    self.front.page = frontend::Page::Loading(
                        frontend::Destination::World,
                        self.front_started.elapsed(),
                    );
                    self.front.online_phase =
                        Some(sandbox_net::session::Phase::WaitingForCharacter);
                    self.front.edited();
                }
                sandbox_net::session::Event::World(world) => {
                    if self.front.page == frontend::Page::World
                        && self.map.id == world.location.map
                        && self.world_job.is_none()
                        && self.world_handoff.is_none()
                    {
                        let flags = self
                            .world_ui
                            .status
                            .as_ref()
                            .and_then(|s| s.attributes.get(&26).copied())
                            .unwrap_or(0);
                        let is_ghost =
                            sandbox_net::actors::is_ghost(world.character.lookface, flags);
                        if !is_ghost && let Some(human) = self.portrait_character.take() {
                            self.character = human;
                            if let Some(renderer) = &mut self.renderer {
                                renderer.reset_character();
                            }
                        }
                        let running = if is_ghost {
                            if self.pre_ghost_running.is_none() {
                                self.pre_ghost_running = Some(self.player.running);
                            }
                            false
                        } else {
                            self.pre_ghost_running.take().unwrap_or(self.player.running)
                        };
                        match movement::Player::new(
                            &self.map,
                            Some([i32::from(world.location.x), i32::from(world.location.y)]),
                            self.character.step_durations(),
                        ) {
                            Ok(mut player) => {
                                player.running = running;
                                self.world_ui.set_running(running);
                                player.facing = -(f32::from(world.location.facing) + 1.0)
                                    * std::f32::consts::FRAC_PI_4;
                                self.player = player;
                                self.initial_spawn = self.player.cell();
                                self.reset_map_runtime(Instant::now());
                                let points = self
                                    .map
                                    .data
                                    .portals
                                    .iter()
                                    .filter_map(|p| {
                                        Some([u16::try_from(p.x).ok()?, u16::try_from(p.y).ok()?])
                                    })
                                    .collect();
                                if let Some(session) = &self.session {
                                    let _ = session.configure_portals(self.map.id, points);
                                    let map = &self.map;
                                    if let Some(grid) = sandbox_net::pathing::Grid::new(
                                        map.data.width,
                                        map.data.height,
                                        |x, y| map.base_walkable([x as i32, y as i32]),
                                    ) {
                                        session.set_walk_grid(map.id, grid);
                                    }
                                }
                                self.world_ready = true;
                                self.world_transfer = false;
                                continue;
                            }
                            Err(error) => {
                                self.online_load_failed(error);
                                return;
                            }
                        }
                    }
                    self.world_started = Some(Instant::now());
                    if let Some(renderer) = &self.renderer {
                        // Art last drawn before this load belongs to the old map.
                        self.texture_floor = renderer.frame();
                    }
                    eprintln!(
                        "Preparing server map {} at ({},{})",
                        world.location.map, world.location.x, world.location.y
                    );
                    self.world_transfer = self.front.page == frontend::Page::World;
                    self.transfer_presented = false;
                    let appearance_revision = self
                        .session
                        .as_ref()
                        .and_then(|s| s.status(None))
                        .map(|s| s.appearance_revision);
                    let reuse = online_world::Reuse {
                        character: (self.world_transfer
                            && appearance_revision.is_some()
                            && self.appearance_revision == appearance_revision
                            && self.appearance_job.is_none())
                        .then(|| self.character.clone()),
                        textures: if self.world_transfer {
                            self.renderer
                                .as_ref()
                                .map_or_else(Default::default, |r| r.prepared_paths())
                        } else {
                            Default::default()
                        },
                    };
                    self.appearance_job = None;
                    self.appearance_revision = appearance_revision;
                    self.world_handoff = None;
                    if let Some(renderer) = &mut self.renderer {
                        renderer.stop_streaming();
                    }
                    if !self.world_transfer {
                        self.front.page = frontend::Page::Loading(
                            frontend::Destination::World,
                            self.front_started.elapsed(),
                        );
                    }
                    self.front.online_phase = Some(sandbox_net::session::Phase::WorldReceived);
                    self.front.notice = None;
                    self.front.confirmation = None;
                    self.front.edited();
                    self.world_ready = false;
                    self.clear_movement_intents();
                    self.npcs.reset_for_map_transfer();
                    self.human_look = Some(online_world::HumanLook::from_world(&world));
                    self.npc_dialog
                        .replace(&mut self.assets, sandbox_net::dialog::Snapshot::default());
                    let root = self.asset_root.clone();
                    let progress = Arc::new(online_world::Progress::default());
                    self.world_progress = Some(progress.clone());
                    let (sender, receiver) = std::sync::mpsc::sync_channel(64);
                    self.world_textures = Some(receiver);
                    let viewport = self.viewport();
                    self.world_job = Some(std::thread::spawn(move || {
                        online_world::Loaded::prepare_with_reuse(
                            &root, &world, &progress, sender, viewport, reuse,
                        )
                        .map_err(|e| e.to_string())
                    }));
                }
                sandbox_net::session::Event::Failed(error) => {
                    eprintln!("Online session failed: {error}");
                    self.reset_online_session();
                    self.front.return_login();
                    self.front.error = Some(format!("Connection failed: {error}"));
                    return;
                }
            }
        }
        let mut textures_pending = self.world_textures.is_some();
        if let (Some(receiver), Some(renderer)) = (&self.world_textures, &mut self.renderer) {
            let started = Instant::now();
            let (max_batch, max_elapsed) = if self.world_transfer {
                (64, Duration::from_millis(24))
            } else {
                (16, Duration::from_millis(8))
            };
            for _ in 0..max_batch {
                match receiver.try_recv() {
                    Ok((path, image)) => {
                        renderer.prepare_texture(&path, image);
                        if let Some(progress) = &self.world_progress {
                            progress
                                .uploaded
                                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        textures_pending = true;
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        textures_pending = false;
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                }
                if started.elapsed() >= max_elapsed {
                    break;
                }
            }
        }
        if let Some(progress) = &self.world_progress {
            self.front.online_progress = Some(progress.status());
        }
        if !textures_pending && self.world_job.as_ref().is_some_and(|job| job.is_finished()) {
            let result = self.world_job.take().expect("finished world job").join();
            match result {
                Ok(Ok(mut world)) if self.session.is_some() => {
                    if let (Some(renderer), Some(assets)) =
                        (&mut self.renderer, world.stream_assets.take())
                        && let Err(error) = renderer.enable_streaming(assets)
                    {
                        self.online_load_failed(error.to_string());
                        return;
                    }
                    self.map = world.map;
                    self.map.gates = sandbox_net::pathing::Gates::visible(
                        self.map.id,
                        self.npcs.records.values(),
                    );
                    self.region_tracker.enter_map(self.map.id);
                    self.cancel_auto_path();
                    self.autorun_end = None;
                    self.character = world.character;
                    self.portrait_character = world.portrait_character;
                    self.player = world.player;
                    self.fireworks.clear();
                    self.sky.clear();
                    if let Some(audio) = &mut self.audio {
                        audio.reset_combat();
                    }
                    self.previous_pose = self.player.pose();
                    self.initial_spawn = self.player.cell();
                    self.held = false;
                    self.queued_jump = None;
                    self.clock.reset();
                    self.last = Instant::now();
                    if let Some(renderer) = &mut self.renderer {
                        if !world.appearance_reused {
                            renderer.reset_character();
                        }
                        renderer.set_map_effects(std::mem::take(&mut world.effects));
                        renderer.prepare_minimap(self.map.id, world.minimap.take());
                        // Resident textures the loader skipped as already uploaded.
                        renderer.touch_textures(&world.retained);
                    }
                    if let (Some(audio), Some(prepared)) = (&mut self.audio, world.audio.take()) {
                        audio.apply(prepared);
                    }
                    self.world_ready = false;
                    self.world_progress = None;
                    self.world_textures = None;
                    self.world_handoff = Some(world_handoff::Handoff {
                        requires_loading_frame: !self.world_transfer,
                        transfer_presented: self.transfer_presented,
                        animations_warmed: world.appearance_reused,
                        started: self.world_started.take().unwrap_or_else(Instant::now),
                        ..Default::default()
                    });
                    self.front.online_progress = Some((0.95, String::new()));
                    self.front.edited();
                }
                Ok(Err(error)) => self.online_load_failed(error),
                Err(_) => self.online_load_failed("Online world asset worker failed".into()),
                _ => {}
            }
        }
    }
    pub(super) fn update_world_handoff(&mut self) -> Result<()> {
        let Some(gate) = &mut self.world_handoff else {
            return Ok(());
        };
        let Some(renderer) = &mut self.renderer else {
            return Ok(());
        };
        renderer.poll_gpu()?;
        let wait_npcs = gate.requires_loading_frame
            && (gate.revision != self.npcs.revision || !self.npcs.ready());
        if wait_npcs || !renderer.assets_ready() {
            if gate.fence.is_some() {
                gate.invalidate();
            }
            gate.revision = self.npcs.revision;
        }
        if gate.ready() {
            let points = self
                .map
                .data
                .portals
                .iter()
                .filter_map(|p| Some([u16::try_from(p.x).ok()?, u16::try_from(p.y).ok()?]))
                .collect();
            if let Some(session) = &self.session
                && session.configure_portals(self.map.id, points)?
            {
                // Lets the session worker re-plan a chase between completed steps.
                let map = &self.map;
                if let Some(grid) =
                    sandbox_net::pathing::Grid::new(map.data.width, map.data.height, |x, y| {
                        map.base_walkable([x as i32, y as i32])
                    })
                {
                    session.set_walk_grid(map.id, grid);
                }
                if let Some(check) = &mut self.warmup_check {
                    let snapshot = session.movement().ok_or("Missing warm-up movement state")?;
                    check.input_ready = session.plan(sandbox_net::movement::Plan::Route {
                        epoch: snapshot.epoch,
                        from: snapshot.destination(),
                        cells: Vec::new(),
                        running: false,
                        durations: [Duration::from_millis(200).into(); 4],
                    })?;
                    check.handoff = Some(
                        serde_json::json!({"passes":gate.passes,"gpuComplete":gate.gpu_ready(),"barPresented":gate.bar_presented,"barComplete":self.front_view.loading_complete(),"npcsReady":self.npcs.ready(),"texturesIdle":renderer.assets_ready(),"warmupSeconds":gate.started.elapsed().as_secs_f64()}),
                    );
                }
                eprintln!(
                    "World handoff ready after {:.2}s: GPU complete, NPCs ready, {}",
                    gate.started.elapsed().as_secs_f64(),
                    if gate.requires_loading_frame {
                        "full bar presented"
                    } else {
                        "direct map transfer"
                    }
                );
                // Both forms stay warm across maps, even if neither was drawn here.
                renderer.touch_textures(&self.npcs.actors.ghosts.texture_paths());
                let freed = renderer.trim_textures(self.texture_floor);
                if freed > 0 {
                    eprintln!("Released {freed} previous-map GPU textures");
                }
                self.world_ready = true;
                self.world_transfer = false;
                self.front.page = frontend::Page::World;
                self.front.online_phase = None;
                self.front.online_progress = None;
                self.front.notice = None;
                self.front.edited();
                self.clear_movement_intents();
                self.last = Instant::now();
                self.frame_stats.reset(self.last);
                self.clock.reset();
                self.previous_pose = self.player.pose();
                self.world_handoff = None;
            }
            return Ok(());
        }
        if gate.gpu_ready() {
            self.front.online_progress = Some((1.0, String::new()));
            return Ok(());
        }
        if gate.fence.is_some() {
            return Ok(());
        }
        if !gate.animations_warmed
            && gate
                .last_draw
                .is_some_and(|last| last.elapsed() < Duration::from_millis(33))
        {
            return Ok(());
        }
        gate.last_draw = Some(Instant::now());
        let mut pose = self.player.pose();
        pose.action = if gate.animations_warmed {
            Action::Idle
        } else {
            Action::ALL[gate.passes % Action::ALL.len()]
        };
        pose.progress = (pose.action != Action::Idle).then_some(0.5);
        renderer.set_server_name(self.front.server_label())?;
        renderer.warm_scene(
            &mut self.assets,
            renderer::Scene {
                map: &self.map,
                character: &self.character,
                portrait_character: self.portrait_character.as_ref(),
                player: &pose,
                npcs: &self.npcs,
            },
            gate.passes as f32 * 0.1,
        )?;
        gate.passes += 1;
        if gate.passes >= gate.required_passes() && self.npcs.ready() && renderer.assets_ready() {
            gate.fence = Some(renderer.gpu_fence());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::next_event;
    use sandbox_net::session::{Event, Phase};
    use std::sync::mpsc::sync_channel;

    #[test]
    fn worker_exit_after_a_full_queue_is_not_an_idle_connection() {
        let (tx, rx) = sync_channel(1);
        assert!(next_event(&rx).is_none());
        tx.try_send(Event::Phase(Phase::WorldReceived)).unwrap();
        assert!(tx.try_send(Event::Failed("timeout".into())).is_err());
        drop(tx);
        assert!(matches!(
            next_event(&rx),
            Some(Event::Phase(Phase::WorldReceived))
        ));
        assert!(matches!(next_event(&rx), Some(Event::Failed(_))));
    }

    #[test]
    fn queued_failure_preserves_the_servers_reason() {
        let (tx, rx) = sync_channel(1);
        tx.try_send(Event::Failed("account rejected".into()))
            .unwrap();
        drop(tx);
        assert!(matches!(next_event(&rx), Some(Event::Failed(s)) if s == "account rejected"));
    }
}
