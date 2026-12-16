use super::*;
impl App {
    pub(super) fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        if now < self.next_redraw {
            return;
        }
        let elapsed = now.duration_since(self.last);
        if elapsed > simulation_clock::MAX_GAP {
            self.previous_pose = self.player.pose();
        }
        self.last = now;
        self.next_redraw = self.fps_limit.map_or(now, |fps| {
            now + Duration::from_secs_f64(1.0 / f64::from(fps))
        });
        if self.front.page != frontend::Page::World {
            self.last = now;
            self.clock.reset();
            self.previous_pose = self.player.pose();
            self.draw_front(event_loop);
            return;
        }
        // Native in-world transfer message; no login loading page/timer.
        if self.world_transfer && !self.world_ready {
            let size = self.viewport().map(|v| v.max(1.) as u32);
            let result = self
                .transfer_view
                .render(size)
                .and_then(|(image, revision)| {
                    self.renderer
                        .as_mut()
                        .ok_or("Missing renderer")?
                        .draw_front(image, revision)
                });
            match result {
                Ok(true) => {
                    self.transfer_presented = true;
                    if let Some(gate) = &mut self.world_handoff {
                        gate.transfer_presented = true;
                    }
                }
                Ok(false) => {}
                Err(error) => {
                    eprintln!("Map transfer presentation: {error}");
                    event_loop.exit();
                }
            }
            return;
        }
        if self.front.online
            && let Some(snapshot) = self.session.as_ref().and_then(|session| session.movement())
        {
            // Movement is published by the network worker before the
            // queued World event can be observed by the UI. Retain the
            // old frame until that destination is installed.
            if snapshot.location.map != self.map.id {
                self.held = false;
                self.queued_jump = None;
                self.online_goal = None;
                self.pending_pickup = None;
                self.poll_network();
                return;
            }
            if snapshot.epoch != self.movement_epoch {
                self.movement_epoch = snapshot.epoch;
                self.online_goal = None;
                self.pending_pickup = None;
                self.held = false;
                self.queued_jump = None;
            }
            if let Err(error) = self.player.present_network(&self.map, snapshot, now) {
                self.online_load_failed(error);
                self.draw_front(event_loop);
                return;
            }
            if let Some(audio) = &mut self.audio {
                audio.update(&self.player);
            }
        }
        let steps = self.clock.advance(elapsed);
        for _ in 0..steps {
            if self.front.online {
                continue;
            }
            self.previous_pose = self.player.pose();
            if !self.player.moving()
                && let Some(target) = self.queued_jump.take()
            {
                self.player
                    .jump(&self.map, target, self.character.duration(Action::Jump));
            } else if self.held && !self.player.moving() {
                self.move_cursor();
            }
            self.player.tick(simulation_clock::STEP.as_secs_f32());
            if let Some(audio) = &mut self.audio {
                audio.update(&self.player);
            }
        }
        let pose = if self.front.online {
            self.player.pose()
        } else {
            movement::Pose::interpolate(self.previous_pose, self.player.pose(), self.clock.alpha())
        };
        let server = self.front.server_label();
        let telemetry = self
            .session
            .as_ref()
            .map(|s| s.telemetry())
            .unwrap_or_default();
        self.world_ui.set_clock(telemetry);
        let cell = if self.front.online {
            self.session
                .as_ref()
                .and_then(|s| s.movement())
                .map(|s| [s.location.x, s.location.y])
        } else {
            let [x, y] = self.player.cell();
            Some([x.max(0) as u16, y.max(0) as u16])
        };
        let banner = world_info::line(
            server,
            cell,
            telemetry.ping_ms,
            self.world_fps,
            telemetry.calendar(now),
        );
        let viewport = self.viewport();
        let overlay = if self.front.has_modal() {
            self.world_dialog.render(&self.front).map(|(i, r)| {
                (
                    i,
                    r.wrapping_mul(2),
                    world_dialog::bounds(&self.front, viewport),
                )
            })
        } else {
            self.npc_dialog.overlay(viewport)
        };
        self.world_ui.set_map(self.map.id);
        if let Some(renderer) = &mut self.renderer {
            renderer.minimap_visible = self.world_ui.minimap_visible;
            renderer.minimap_region = self.region_tracker.current_name().map(str::to_owned);
            renderer.region_banner = self
                .region_tracker
                .active_banner()
                .map(|(name, started)| (name.to_owned(), started));
            renderer.autorun_effect = if let Some(started) = self.autorun_started {
                Some(("autorun".to_owned(), started, true))
            } else {
                self.autorun_end
                    .filter(|t| t.elapsed() < Duration::from_secs(3))
                    .map(|started| ("autorun_end".to_owned(), started, false))
            };
            renderer.hero_level = self
                .world_ui
                .status
                .as_ref()
                .map_or(1, |s| s.character.level);
            renderer.revive_started = self.world_ui.status.as_ref().and_then(|s| s.revive_started);
            renderer.sync_speech(&self.world_ui, &self.npcs.actors.records);
            renderer.weather = self.world_ui.status.as_ref().and_then(|s| s.weather);
            renderer.ko_display = self.world_ui.status.as_ref().and_then(|s| {
                let flags = s.attributes.get(&26).copied().unwrap_or(0);
                if flags & 0x20 != 0 {
                    return None;
                }
                let normal = self
                    .world_ui
                    .preferences
                    .counter
                    .then_some(s.normal_ko_count);
                let active_xp = (flags & 0x10 == 0 && flags & 0x84_0000 != 0)
                    .then_some((s.xp_ko_count, flags & 0x40000 != 0));
                let xp_bonus = self
                    .world_ui
                    .preferences
                    .counter
                    .then_some(s.xp_ko_bonus)
                    .flatten();
                (normal.is_some() || active_xp.is_some() || xp_bonus.is_some()).then_some(
                    renderer::KoDisplay {
                        normal,
                        active_xp,
                        xp_bonus,
                    },
                )
            });
            if self.world_ui.screen_move
                && self.front.page == frontend::Page::World
                && !self.front.has_modal()
                && self.cursor[0] >= 0.0
                && self.cursor[1] >= 0.0
                && self.cursor[0] <= viewport[0]
                && self.cursor[1] <= viewport[1]
            {
                let edge = 24.0;
                let step = 12.0;
                let dx = if self.cursor[0] < edge {
                    -step
                } else if self.cursor[0] > viewport[0] - edge {
                    step
                } else {
                    0.0
                };
                let dy = if self.cursor[1] < edge {
                    -step
                } else if self.cursor[1] > viewport[1] - edge {
                    step
                } else {
                    0.0
                };
                renderer.camera_pan[0] =
                    (renderer.camera_pan[0] + dx).clamp(-viewport[0] * 0.6, viewport[0] * 0.6);
                renderer.camera_pan[1] =
                    (renderer.camera_pan[1] + dy).clamp(-viewport[1] * 0.6, viewport[1] * 0.6);
            } else if !self.world_ui.screen_move {
                renderer.camera_pan = [0.0, 0.0];
            }
            let draw_started = Instant::now();
            let result = renderer.set_world_info(&banner).and_then(|()| {
                renderer.draw(
                    &mut self.assets,
                    renderer::Scene {
                        map: &self.map,
                        character: &self.character,
                        portrait_character: self.portrait_character.as_ref(),
                        player: &pose,
                        npcs: &self.npcs,
                    },
                    self.clock.presentation_seconds(),
                    overlay,
                )
            });
            match result {
                Ok(true) => {
                    self.frame_stats_count += 1;
                    if self
                        .warmup_check
                        .as_mut()
                        .is_some_and(|check| check.frame(elapsed, draw_started.elapsed()))
                    {
                        self.finish_warmup_check(event_loop, None);
                        return;
                    }
                }
                Ok(false) => {}
                Err(error) => {
                    self.error = Some(error.to_string());
                    event_loop.exit();
                    return;
                }
            }
        }
        if let Some(window) = &self.window {
            let elapsed = self.frame_stats_since.elapsed();
            if elapsed.as_secs_f64() >= 0.5 {
                let seconds = elapsed.as_secs_f64();
                let frames = f64::from(self.frame_stats_count);
                self.world_fps = Some((frames / seconds).round() as u32);
                let frame_time = if frames > 0.0 {
                    format!("{:.2} ms", seconds * 1000.0 / frames)
                } else {
                    "-- ms".to_owned()
                };
                window.set_title(&format!(
                            "Conquer 5065 | {} | [{server}] | {} | {} | Zoom: {:.0}% | FPS: {:.1} | Frame: {frame_time} | Cap: {}",
                            if self.front.online {"Online"} else {"Offline preview"},
                            self.character.name,
                            self.character.profession_name(),
                            self.renderer.as_ref().map_or(100.0, |renderer| renderer.zoom_factor() * 100.0),
                            frames / seconds,
                            self.fps_limit
                                .map_or_else(|| "display".to_owned(), |fps| fps.to_string()),
                        ));
                self.frame_stats_since = Instant::now();
                self.frame_stats_count = 0;
            }
        }
    }
}
