use super::*;
impl App {
    pub(super) fn route_world_pointer(&mut self) {
        let viewport = self.viewport();
        let active =
            self.focused && self.front.page == frontend::Page::World && !self.front.has_modal();
        let allow_dialog = active && !self.world_ui.modal();
        let over_dialog = allow_dialog && self.npc_dialog.contains(self.cursor, viewport);
        if !allow_dialog {
            self.npc_pressed = None;
        }
        self.world_ui.route_pointer(
            if active { self.cursor } else { [-1.; 2] },
            viewport,
            over_dialog,
        );
        self.npc_dialog
            .pointer(if allow_dialog { self.cursor } else { [-1.; 2] }, viewport);
    }
    /// Forgets the attack intent (UI mirror and the worker's chase) without
    /// touching movement or attacks already in flight.
    pub(super) fn end_attack_intent(&mut self) {
        if self.pending_attack.take().is_some()
            && let Some(session) = &self.session
        {
            session.end_chase();
        }
    }
    pub(super) fn cancel_attack_intent(&mut self) {
        if !self.front.online && self.pending_attack.is_some() {
            self.player.stop();
        }
        self.pending_attack = None;
        if let Some(session) = &self.session {
            // An approach stops its future steps (the committed step finishes);
            // an engaged chase cancels its attacks.
            if session.cancel_chase() {
                self.online_goal = None;
                self.held = false;
            }
        }
        // Do not clear combat presentation events or reset their animation clock.
        // Cancelling an intent never truncates the accepted attack's finite clip.
    }
    pub(super) fn attack_animating(&self) -> bool {
        if self.session.as_ref().is_some_and(|s| s.attack_busy()) {
            return true;
        }
        self.npcs
            .actors
            .events
            .iter()
            .rev()
            .find_map(|(_, received, event)| {
                event.hero_swing(self.npcs.local_identity).map(|p| {
                    // Server bow repeats have no new movement commitment.
                    // Otherwise a continuous volley can starve a queued jump.
                    if p.kind == 25 && p.server_swing {
                        return false;
                    }
                    self.npcs
                        .actors
                        .swing_progress(
                            *received,
                            self.character.duration(Action::swing(p.swing)),
                            std::time::Instant::now(),
                        )
                        .is_some()
                })
            })
            .unwrap_or(false)
    }
    pub(super) fn update_attack(&mut self) {
        if !self.attack_animating()
            && self
                .session
                .as_ref()
                .and_then(|s| s.movement())
                .is_some_and(|m| m.step.is_none())
            && let Some(target) = self.queued_jump.take()
        {
            self.move_online_to(target, true);
        }
        if self.pending_attack.is_none() {
            return;
        }
        if !self.front.online {
            self.update_preview_attack();
            return;
        }
        if !self.focused
            || !self.world_ready
            || self.front.page != frontend::Page::World
            || self.front.has_modal()
            || self.world_ui.modal()
        {
            self.pending_attack = None;
            if let Some(session) = &self.session {
                session.cancel_chase();
            }
            return;
        }
        // The session worker owns approach, re-planning and the attack itself;
        // here we only notice that it has finished or given up.
        if !self.session.as_ref().is_some_and(|s| s.chasing()) {
            self.pending_attack = None;
        }
    }
    pub(super) fn update_interactions(&mut self) {
        if self.front.page != frontend::Page::World {
            return;
        }
        self.update_team_map();
        self.update_team_follow();
        self.update_auto_path();
        let Some(session) = &self.session else {
            return;
        };
        if let Some(intent) = self.pending_booth {
            let tile = match session.booth_target(intent.target.identity) {
                Ok(p) => Some(p),
                Err(error) => {
                    self.pending_booth = None;
                    self.online_goal = None;
                    session.stop();
                    let _ = session.push_system_notice(error.to_string());
                    None
                }
            };
            let ready = session.movement().map(|m| {
                intent.poll(
                    m,
                    tile.map(|tile| pickup::Booth {
                        tile,
                        ..intent.target
                    }),
                    self.player.position,
                )
            });
            if !self.focused
                || !self.world_ready
                || self.front.has_modal()
                || self.world_ui.modal()
                || self.is_dead()
            {
                self.pending_booth = None;
            } else if ready == Some(pickup::State::Ready) {
                self.pending_booth = None;
                if let Err(e) = session.booth_open(intent.target.identity) {
                    let _ = session.push_system_notice(e.to_string());
                }
            } else if ready != Some(pickup::State::Waiting)
                || (self.online_goal.is_none()
                    && session
                        .movement()
                        .is_none_or(|m| Some(m.destination()) != tile))
            {
                self.pending_booth = None;
            }
        }
        if let Some(intent) = self.pending_pickup {
            let state = session
                .movement()
                .zip(self.world_ui.status.as_ref())
                .map(|(m, s)| {
                    intent.poll(
                        m,
                        s.ground
                            .iter()
                            .map(|i| i.target())
                            .find(|t| *t == intent.target),
                        self.player.position,
                    )
                });
            if !self.focused
                || !self.world_ready
                || self.front.has_modal()
                || self.world_ui.modal()
                || !matches!(state, Some(pickup::State::Waiting))
            {
                self.pending_pickup = None;
                if self.focused
                    && self.world_ready
                    && !self.front.has_modal()
                    && !self.world_ui.modal()
                    && state == Some(pickup::State::Ready)
                    && let Err(error) = session.pickup(intent.target)
                {
                    self.front.notice = Some(error.to_string());
                    self.front.edited();
                }
            }
        }
        if !self.front.has_modal()
            && self.world_ready
            && !self.world_ui.help_open()
            && let Some(event) = session.take_training_event()
        {
            use sandbox_net::session::training::TrainingEvent;
            match event {
                TrainingEvent::Logout => {
                    self.front.return_login();
                    self.reset_online_session();
                    return;
                }
                TrainingEvent::Denied => {
                    self.front.notice = Some("Offline training is unavailable here.".into())
                }
                TrainingEvent::Offer(offer) => {
                    let message = self
                        .world_ui
                        .training_level()
                        .map_or_else(|| "?".into(), |v| format!("{v:.5}"));
                    self.front.confirmation = Some(frontend::Confirmation::Training(
                        offer,
                        message,
                        self.world_ui
                            .status
                            .as_ref()
                            .and_then(|s| s.attributes.get(&30).copied()),
                    ));
                }
            }
            self.front.edited();
            return;
        }
        if let Some(dialog) = session.take_open_dialog() {
            self.npc_pressed = None;
            self.npc_dialog
                .replace(&mut self.assets, sandbox_net::dialog::Snapshot::default());
            match dialog {
                sandbox_net::state::OpenDialog::Propose => {
                    self.world_ui.social_ui.target_pick =
                        Some(crate::enums::world_ui::TargetPick::Propose);
                    let _ =
                        session.push_system_notice("Click a player to propose marriage.".into());
                }
                sandbox_net::state::OpenDialog::Enchant => self.world_ui.open_enchant(),
                sandbox_net::state::OpenDialog::Fuse => {
                    self.world_ui
                        .open_craft_items(self.last_npc_id.unwrap_or(35016));
                }
                sandbox_net::state::OpenDialog::Compose => self.world_ui.open_compose(),
            }
        }
        let page = session.dialog();
        if let Some(id) = self.world_ui.service() {
            let nearby = session
                .npcs(None)
                .zip(session.movement())
                .is_some_and(|(n, m)| {
                    n.npcs.iter().any(|n| {
                        n.identity == id
                            && n.x.abs_diff(m.location.x) <= 18
                            && n.y.abs_diff(m.location.y) <= 18
                    })
                });
            if !nearby {
                self.world_ui.close();
            }
        }
        if page.revision != self.npc_dialog.page.revision {
            self.npc_pressed = None;
            self.npc_dialog.replace(&mut self.assets, page);
            self.npc_dialog.update_progress(&self.world_ui);
            self.route_world_pointer();
        }
    }
    pub(super) fn finish_warmup_check(
        &mut self,
        event_loop: &ActiveEventLoop,
        error: Option<String>,
    ) {
        if error.is_none()
            && let Some(check) = &mut self.warmup_check
        {
            if let Some(status) = &self.world_ui.status
                && let Some(handoff) = &mut check.handoff
            {
                handoff["liveAttributes"] = serde_json::json!(status.attributes);
                handoff["displayCapacities"] =
                    serde_json::json!(self.world_ui.display_capacities());
                handoff["battlePower"] =
                    serde_json::json!(sandbox_net::battle_power::calculate(status).total());
                handoff["nobilityBonus"] =
                    serde_json::json!(status.nobility.as_ref().map(|n| n.bonus));
                handoff["nobilityPacketBytes"] =
                    serde_json::json!(status.nobility.as_ref().map(|n| n.raw.len()));
            }
            #[cfg(feature = "dev-checks")]
            if let Err(error) = self.world_ui.export(
                &check.output.with_extension("ui"),
                &self.character,
                &mut self.assets,
            ) {
                self.error = Some(format!("UI export failed: {error}"));
            }
        }
        if let Some(check) = self.warmup_check.take()
            && let Err(failure) = check.finish(error.as_deref())
        {
            self.error = Some(failure.to_string());
        }
        self.session = None;
        self.appearance_job = None;
        self.appearance_revision = None;
        self.world_ui.clear();
        event_loop.exit();
    }
    pub(super) fn npc_answer(&mut self, link: u8) {
        if let Some(session) = &self.session
            && let Err(error) =
                session.answer(self.npc_dialog.page.revision, link, &self.npc_dialog.input)
        {
            self.front.notice = Some(error.to_string());
            self.front.edited();
        }
    }
    pub(super) fn update_npcs(&mut self) {
        self.npcs.actors.extra_effects = self.world_ui.status_effect_names();
        if let Some(status) = &self.world_ui.status
            && self.npcs.actors.learned != status.skills
        {
            self.npcs.actors.learned = status.skills.clone();
        }
        if self.npcs.actors.magic.is_none() {
            let heal_skills = self
                .world_ui
                .magic
                .records
                .values()
                .filter(|d| d.sort() == 2)
                .filter_map(|d| u16::try_from(d.identity).ok())
                .collect();
            if let Some(session) = &self.session {
                session.set_heal_skills(heal_skills);
            }
            self.npcs.actors.magic = Some(self.world_ui.magic.clone());
            self.npcs.actors.flying_objects = self.world_ui.flying_objects.clone();
        }
        if self.npcs.actors.status_catalog.is_none() {
            self.npcs.actors.status_catalog = Some(self.world_ui.status_effects.clone());
        }
        if let Some(session) = &self.session {
            self.npcs.local_identity = session.movement().map_or(0, |s| s.identity);
            if let Some(snapshot) = session.npcs(self.npcs.revision) {
                self.npcs.replace(snapshot);
                self.map.gates =
                    sandbox_net::pathing::Gates::visible(self.map.id, self.npcs.records.values());
            }
        }
        if self.session.is_some() || self.snapshot_preview() {
            if self.npcs.actors.action_delay.is_none() {
                self.npcs.actors.action_delay = Some(self.world_ui.action_delay.clone());
                self.npcs.actors.weapon_effects = Some(self.world_ui.weapon_effects.clone());
            }
            if let Some(status) = &self.world_ui.status {
                let held = |slot: u8| {
                    status
                        .items
                        .iter()
                        .find(|i| i.slot == slot)
                        .map_or(0, |i| i.kind)
                };
                self.npcs.actors.hero_attacker = actors::Attacker {
                    lookface: status.character.lookface,
                    right: held(4),
                    left: held(5),
                };
                if let Some(guild) = &status.guild {
                    let gname = guild.name.as_deref().unwrap_or("");
                    let grank = if matches!(guild.rank, 0 | 1 | 50) {
                        String::new()
                    } else {
                        guild.position()
                    };
                    if self.character.guild != gname || self.character.guild_rank != grank {
                        self.character.guild = gname.to_owned();
                        self.character.guild_rank = grank;
                        if let Some(renderer) = &mut self.renderer {
                            renderer.reset_label();
                        }
                    }
                } else if !self.character.guild.is_empty() || !self.character.guild_rank.is_empty()
                {
                    self.character.guild.clear();
                    self.character.guild_rank.clear();
                    if let Some(renderer) = &mut self.renderer {
                        renderer.reset_label();
                    }
                }
            }
            let flags = self.local_flags();
            // The transform and the ghost flag can clear in separate packets.
            // Synchronize before intake so late hits cannot stop the new life.
            let pose_flags = if self.is_ghost() {
                flags | 0x400
            } else {
                flags
            };
            let second_rebirth = self.world_ui.status.as_ref().is_some_and(|status| {
                status.character.identity == self.npcs.local_identity
                    && status.attributes.get(&23) == Some(&2)
            });
            self.npcs
                .actors
                .sync_role_status(self.npcs.local_identity, pose_flags, second_rebirth);
            if pose_flags & 0x420 != 0 {
                self.spell_stun_until = None;
            }
            let hero = self.player.pose();
            // Native passability for knockback flights (0x4b48a6): inside the map,
            // the cell's access word is not 1 and no NPC closes the cell.
            let map = &self.map;
            let npcs = &self.npcs.records;
            let open = |p: [i32; 2]| {
                p[0] >= 0
                    && p[1] >= 0
                    && map
                        .data
                        .cell(p[0] as u32, p[1] as u32)
                        .is_some_and(|c| c.access != 1)
                    && !npcs.values().any(|n| crate::npc::closes_cell(n, p))
            };
            let now = std::time::Instant::now();
            self.npcs.actors.intake_hits(
                hero.action,
                hero.position,
                // Native facing index from the pose's radians (-(index + 1) * pi / 4).
                ((-hero.facing / std::f32::consts::FRAC_PI_4).round() as i32 - 1).rem_euclid(8)
                    as u16,
                &open,
                &self.character,
                now,
            );
            if let Some(until) = self.npcs.actors.take_local_spell_stun(&self.character, now) {
                self.held = false;
                self.online_goal = None;
                self.queued_jump = None;
                self.pending_pickup = None;
                self.player.stop();
                if let Some(session) = &self.session {
                    session.stun_stop();
                }
                self.cancel_auto_path();
                self.spell_stun_until =
                    Some(self.spell_stun_until.map_or(until, |prev| prev.max(until)));
            }
            self.npcs
                .actors
                .sync_nobility(self.world_ui.status.as_ref());
            // Native 0x4a8a52: the active-XP indicator and its extra-time hold.
            let fire = self.world_ui.status.as_ref().and_then(|s| {
                crate::xp_timer::fire_remaining(
                    flags,
                    s.attributes
                        .get(&22)
                        .and_then(|v| u32::try_from(*v).ok())
                        .unwrap_or(0),
                    s.xp_active_since?.elapsed(),
                    s.xp_active_started?.elapsed(),
                )
            });
            self.npcs
                .actors
                .set_xp_fire(fire, std::time::Instant::now());
            if (self.world_ready || self.snapshot_preview())
                && self.front.page == frontend::Page::World
                && let Some(audio) = &mut self.audio
            {
                audio.combat(
                    &self.npcs.actors.events,
                    self.npcs.local_identity,
                    self.player.position,
                    &self.npcs.actors,
                );
            }
        }
        if (self.session.is_some() || self.snapshot_preview())
            && (self.front.page == frontend::Page::World
                || self.world_job.is_some()
                || self.world_handoff.is_some())
        {
            self.npcs.poll(&self.asset_root);
            if self.session.is_some()
                && let Some(renderer) = &mut self.renderer
            {
                self.npcs.actors.ghosts.poll(&self.asset_root, renderer);
            }
        }
    }
    /// Discards every piece of per-session state so nothing from a finished
    /// connection (queued attacks, jumps, goals, an open dialog, in-flight
    /// loads) can act on the next one.
    pub(super) fn reset_online_session(&mut self) {
        self.human_look = None;
        self.session = None;
        self.appearance_job = None;
        self.appearance_revision = None;
        self.portrait_character = None;
        self.pre_ghost_running = None;
        self.world_ui.clear();
        self.world_job = None;
        self.world_handoff = None;
        self.world_progress = None;
        self.world_textures = None;
        self.world_ready = false;
        self.world_transfer = false;
        self.transfer_presented = false;
        self.npcs = npc::Scene::default();
        self.held = false;
        self.queued_jump = None;
        self.spell_stun_until = None;
        self.player.stop();
        self.fireworks.clear();
        self.sky.clear();
        if let Some(audio) = &mut self.audio {
            audio.reset_combat();
        }
        self.online_goal = None;
        self.cancel_auto_path();
        self.autorun_end = None;
        self.region_tracker.reset();
        self.pending_pickup = None;
        self.pending_attack = None;
        self.movement_epoch = 0;
        self.npc_pressed = None;
        self.npc_dialog
            .replace(&mut self.assets, sandbox_net::dialog::Snapshot::default());
    }
    pub(super) fn online_load_failed(&mut self, error: String) {
        eprintln!("Online world load failed: {error}");
        self.reset_online_session();
        self.front.return_login();
        self.front.error = Some(format!("Could not load server world: {error}"));
    }
}
