use super::*;

fn next_frame(deadline: Instant, now: Instant, limit: Option<u32>) -> Instant {
    let Some(fps) = limit else {
        return now;
    };
    // Keep timer jitter out of subsequent frames. Drop the backlog after a stall.
    let period = Duration::from_secs_f64(1.0 / f64::from(fps));
    let next = deadline + period;
    if now >= next + period {
        now + period
    } else {
        next
    }
}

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
        let frames_config = self.world_ui.preferences.frames;
        self.next_redraw = next_frame(self.next_redraw, now, frames_config.limit());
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
                self.clear_movement_intents();
                self.poll_network();
                return;
            }
            if snapshot.epoch != self.movement_epoch {
                self.movement_epoch = snapshot.epoch;
                self.clear_movement_intents();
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
                self.preview_jump(target);
            } else if self.held && !self.player.moving() {
                self.move_cursor();
            }
            self.player
                .tick(&self.map, simulation_clock::STEP.as_secs_f32());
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
        if let Some(renderer) = &mut self.renderer
            && let Some(message) = renderer.screenshot_notice()
        {
            self.world_ui.push_local_notice(message);
        }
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
            self.frame_stats.world_fps,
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
            renderer.npc_overlay = !self.front.has_modal();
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
            renderer.form_countdown = self.world_ui.form_countdown();
            renderer.sync_speech(&self.world_ui, &self.npcs.actors.records);
            renderer.fireworks.clear();
            renderer.fireworks.extend(self.fireworks.sprites());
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
            // 0x469599 samples VK_MENU (Alt) and the Check46 flag together.
            if !self.world_ui.screen_move {
                renderer.camera_pan = [0.; 2];
            } else if self.focused
                && self.modifiers.alt_key()
                && !self.front.has_modal()
                && !self.world_ui.modal()
                && !self.world_ui.pointer_captured()
                && !renderer.minimap_captured()
                && self.npc_pressed.is_none()
                && !self.world_transfer
                && (!self.front.online || self.world_ready)
            {
                crate::scene_zoom::pan_camera(
                    &mut renderer.camera_pan,
                    self.cursor,
                    viewport,
                    elapsed,
                );
            }
            // Weather follows the camera this frame will use. It keeps falling
            // through death and revival; only leaving the map drops it at once.
            let world = !self.front.online || self.world_ready;
            let (origin, size) = renderer.view(&self.map, pose.position);
            let map = &self.map;
            self.sky.advance(
                Instant::now(),
                self.world_ui
                    .status
                    .as_ref()
                    .filter(|_| world)
                    .and_then(|s| Some((s.weather?, s.weather_packets))),
                crate::weather::View {
                    origin: origin.map(|v| v.round() as i32),
                    size: size.map(|v| v as i32),
                },
                &|point| map.blocked_at(point.map(|v| v as f32)),
            );
            renderer.weather.clear();
            renderer.weather.extend_from_slice(self.sky.shapes());
            let draw_started = Instant::now();
            self.npcs.advance_motions(self.clock.presentation_seconds());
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
                    self.frame_stats.count += 1;
                    let stats = renderer.last_stats();
                    if self
                        .warmup_check
                        .as_mut()
                        .is_some_and(|check| check.frame(elapsed, draw_started.elapsed(), stats))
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
            let sampled_at = Instant::now();
            let elapsed = sampled_at.duration_since(self.frame_stats.since);
            if elapsed.as_secs_f64() >= 0.5 {
                if self.world_ui.panel == Some(world_ui::Panel::Settings) {
                    self.world_ui.set_refresh_rate(
                        window
                            .current_monitor()
                            .and_then(|m| m.refresh_rate_millihertz()),
                    );
                }
                let seconds = elapsed.as_secs_f64();
                let frames = f64::from(self.frame_stats.count);
                self.frame_stats.world_fps = Some((frames / seconds).round() as u32);
                let frame_time = if frames > 0.0 {
                    format!("{:.2} ms", seconds * 1000.0 / frames)
                } else {
                    "-- ms".to_owned()
                };
                window.set_title(&world_title(
                    self.front.online,
                    &self.character.name,
                    self.character.profession_name(),
                    self.renderer
                        .as_ref()
                        .map_or(100.0, |renderer| renderer.zoom_factor() * 100.0),
                    frames / seconds,
                    &frame_time,
                    &frames_config.limit().map_or_else(
                        || {
                            if frames_config.vsync {
                                "display"
                            } else {
                                "unlimited"
                            }
                            .to_owned()
                        },
                        |fps| fps.to_string(),
                    ),
                ));
                self.frame_stats.reset(sampled_at);
            }
        }
    }
}

pub(super) fn initial_title(online: bool) -> &'static str {
    if online {
        "Conquer 5065 | FPS: -- | Frame: -- ms"
    } else {
        "Conquer 5065 | Offline preview | FPS: -- | Frame: -- ms"
    }
}

pub(super) fn frontend_title(online: bool, phase: &str, fps: f64, frame_ms: f64) -> String {
    if online {
        format!("Conquer 5065 | {phase} | FPS: {fps:.1} | Frame: {frame_ms:.2} ms")
    } else {
        format!(
            "Conquer 5065 | Offline preview | {phase} | FPS: {fps:.1} | Frame: {frame_ms:.2} ms"
        )
    }
}

pub(super) fn world_title(
    online: bool,
    name: &str,
    profession: &str,
    zoom_pct: f32,
    fps: f64,
    frame_time: &str,
    cap: &str,
) -> String {
    if online {
        format!(
            "Conquer 5065 | {name} | {profession} | Zoom: {zoom_pct:.0}% | FPS: {fps:.1} | Frame: {frame_time} | Cap: {cap}"
        )
    } else {
        format!(
            "Conquer 5065 | Offline preview | {name} | {profession} | Zoom: {zoom_pct:.0}% | FPS: {fps:.1} | Frame: {frame_time} | Cap: {cap}"
        )
    }
}

#[test]
fn online_titlebar_omits_online_tag_and_server_name() {
    assert_eq!(initial_title(true), "Conquer 5065 | FPS: -- | Frame: -- ms");
    assert!(initial_title(false).contains("Offline preview"));

    let front_online = frontend_title(true, "Login", 60.0, 16.67);
    assert!(!front_online.contains("Online"));
    assert!(front_online.contains("Login"));
    assert!(frontend_title(false, "Login", 60.0, 16.67).contains("Offline preview"));

    let world_online = world_title(true, "Hero", "Trojan", 100.0, 60.0, "16.67 ms", "display");
    assert!(world_online.contains("Hero"));
    assert!(world_online.contains("Trojan"));
    assert!(!world_online.contains("Online"));
    assert!(!world_online.contains('['));
    assert!(
        world_title(false, "Hero", "Trojan", 100.0, 60.0, "16.67 ms", "display")
            .contains("Offline preview")
    );
}

#[test]
fn timer_jitter_does_not_accumulate_or_create_a_stall_backlog() {
    let start = Instant::now();
    for fps in [30, 60, 70, 90, 120, 144, 165, 240] {
        let mut deadline = start;
        for _ in 0..fps {
            let wake = deadline + Duration::from_millis(2);
            deadline = next_frame(deadline, wake, Some(fps));
        }
        assert!((deadline - start).abs_diff(Duration::from_secs(1)) < Duration::from_micros(1));
        let resumed = deadline + Duration::from_secs(2);
        assert_eq!(next_frame(deadline, resumed, None), resumed);
        assert_eq!(
            next_frame(deadline, resumed, Some(fps)),
            next_frame(resumed, resumed, Some(fps))
        );
    }
}
