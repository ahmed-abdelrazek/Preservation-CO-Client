use super::*;
impl View {
    pub fn update(&mut self, status: sandbox_net::state::Snapshot) {
        if self
            .status
            .as_ref()
            .is_none_or(|old| old.character.identity != status.character.identity)
        {
            self.social_ui = Default::default();
            self.exp_visible = false;
            self.exp_gain = None;
            self.load_names(status.character.identity);
            self.load_communication(status.character.identity);
        } else if let Some(old) = &self.status
            && let (Some(prev), Some(next)) = (
                old.attributes.get(&5).copied(),
                status.attributes.get(&5).copied(),
            )
            && next > prev
        {
            self.exp_gain = Some((next - prev, std::time::Instant::now()));
        }
        if let Some(Panel::Warehouse(id)) = self.panel
            && self.sash_rows(id).is_some()
            && !status.items.iter().any(|i| {
                i.identity == id
                    && i.slot == 0
                    && sandbox_net::warehouse::sash_capacity(i.kind).is_some()
            })
        {
            self.panel = None;
            self.selected_stored = None;
        }
        if !status.team.is_leader(status.character.identity) {
            self.social_ui.team_options_open = false;
        }
        self.social_ui.team_selection = self
            .social_ui
            .team_selection
            .filter(|id| status.team.members.iter().any(|m| m.identity == *id));
        self.social_ui.team_follow = self
            .social_ui
            .team_follow
            .filter(|id| status.team.leader_id == Some(*id));
        self.sync_guild_view(status.guild.as_ref());
        self.sync_market(&status);
        self.update_whispers(&status);
        if let Some(msg) = status.broadcasts.last()
            && self
                .social_ui
                .comm
                .pigeon
                .is_none_or(|(id, _)| id != msg.id)
        {
            self.social_ui.comm.pigeon = Some((msg.id, std::time::Instant::now()));
        }
        self.record_communication(&status);
        self.craft_ui.prune(&status.items);
        if self
            .selected_skill
            .is_some_and(|id| !self.skill_retainable_for(&status, id))
        {
            self.selected_skill = None;
            self.revision = self.revision.wrapping_add(1);
        }
        if self
            .selected_proficiency
            .is_some_and(|id| !status.proficiencies.iter().any(|p| p.identity == id))
        {
            self.selected_proficiency = None;
            self.revision = self.revision.wrapping_add(1);
        }
        if self
            .viewed_skill
            .is_some_and(|id| !status.skills.iter().any(|s| s.identity == id))
        {
            self.viewed_skill = None;
            self.revision = self.revision.wrapping_add(1);
        }
        let xp = |s: &sandbox_net::state::Snapshot| {
            s.attributes.get(&26).is_some_and(|flags| flags & 16 != 0)
        };
        if !xp(&status)
            || self
                .status
                .as_ref()
                .is_none_or(|old| !xp(old) || old.xp_started != status.xp_started)
        {
            self.xp_dismissed = false;
        }
        if self
            .status
            .as_ref()
            .is_some_and(|old| old.character.identity != status.character.identity)
        {
            self.purchase = None;
        }
        self.bag.sync(
            status
                .items
                .iter()
                .filter(|i| {
                    i.slot == 0
                        && !(status.booth.own_booth
                            && status
                                .booth
                                .items
                                .iter()
                                .any(|item| item.item_id == i.identity))
                })
                .map(|i| i.identity),
        );
        if self.drag.as_ref().is_some_and(|d| match &d.source {
            DragSource::Owned(item) => !status
                .items
                .iter()
                .any(|i| i.identity == item.identity && i.raw == item.raw),
            DragSource::Stored { npc, item } => !status.warehouse.as_ref().is_some_and(|w| {
                w.npc == *npc
                    && w.items
                        .iter()
                        .any(|i| i.identity == item.identity && i.raw == item.raw)
            }),
            _ => !self.drag_valid(&d.source),
        }) {
            self.drag = None;
            self.pressed = None;
        }
        if self
            .allocation
            .as_ref()
            .is_some_and(|a| a.acknowledged(status.attributes.get(&11).copied()))
        {
            self.allocation = None;
            self.revision = self.revision.wrapping_add(1);
        }
        if self
            .social_ui
            .lock_item
            .is_some_and(|id| !status.items.iter().any(|i| i.identity == id && i.slot == 0))
        {
            self.social_ui.lock_item = None;
        }
        for choice in [&mut self.selected_item, &mut self.drop_confirmation] {
            if let Some((id, _)) = *choice {
                let unchanged = self
                    .status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == id))
                    .zip(status.items.iter().find(|i| i.identity == id))
                    .is_some_and(|(a, b)| a.raw == b.raw);
                *choice = unchanged.then_some((id, status.revision));
            }
        }
        let changed = self.status.as_ref().is_none_or(|old| {
            if old
                .items
                .iter()
                .filter(|i| [4, 5].contains(&i.slot))
                .map(|i| (i.identity, i.kind, i.slot))
                .ne(status
                    .items
                    .iter()
                    .filter(|i| [4, 5].contains(&i.slot))
                    .map(|i| (i.identity, i.kind, i.slot)))
            {
                return true;
            }
            if render_compose::equipped_arrows(old) != render_compose::equipped_arrows(&status)
                || old.skills != status.skills
                || old.proficiencies != status.proficiencies
                || old.xp_started != status.xp_started
                || old.xp_active_started != status.xp_active_started
                || old.active_form() != status.active_form()
                || old.is_ghost() != status.is_ghost()
                || old.has_heaven_blessing() != status.has_heaven_blessing()
                || old.attributes.get(&26) != status.attributes.get(&26)
            {
                return true;
            }
            if self
                .hotbar
                .slots
                .iter()
                .any(|b| matches!(b, Some(crate::hotbar::Binding::Consumable(_))))
                && old
                    .items
                    .iter()
                    .map(|i| (&i.identity, &i.kind, &i.slot, &i.raw))
                    .ne(status
                        .items
                        .iter()
                        .map(|i| (&i.identity, &i.kind, &i.slot, &i.raw)))
            {
                return true;
            }
            if self.panel == Some(Panel::ItemLock) && old.items != status.items
                || old.unlocking != status.unlocking
                || old.social.partners_loaded != status.social.partners_loaded
                || old.team != status.team
                || old.trade != status.trade
                || old.booth != status.booth
                || old.social.partners != status.social.partners
                || old.pending_prompt != status.pending_prompt
                || old.pk_mode != status.pk_mode
                || old.social.score_rows != status.social.score_rows
                || old.social.mentor_power != status.social.mentor_power
                || old.social.guide.confirmed_share != status.social.guide.confirmed_share
                || old.messages != status.messages
                || (!self.gpu_pointer
                    && (old.system_notices != status.system_notices
                        || old.gm_notice != status.gm_notice))
                || old.broadcasts != status.broadcasts
                || old.whispers != status.whispers
                || old.social.whisper_profiles != status.social.whisper_profiles
                || old.queue != status.queue
                || old.blacklist != status.blacklist
                || old.inspected_equipment != status.inspected_equipment
                || old.status_icons != status.status_icons
                || old.nobility != status.nobility
                || old.online_training_points != status.online_training_points
            {
                return true;
            }
            if old.revision != status.revision
                && (self.inventory
                    || self.panel.is_some()
                    || self.battle_power && self.power_page.is_some())
            {
                return true;
            }
            if (self.panel == Some(Panel::Status) || self.battle_power)
                && sandbox_net::battle_power::calculate(old)
                    != sandbox_net::battle_power::calculate(&status)
            {
                return true;
            }
            if self.vitals.maxima(old) != self.vitals.maxima(&status) {
                return true;
            }
            let keys: &[u32] = if self.panel == Some(Panel::Status) {
                &[0, 1, 2, 3, 5, 6, 7, 9, 11, 13, 14, 15, 16, 17, 28]
            } else {
                &[0, 1, 2, 3, 5, 9, 13, 28]
            };
            keys.iter()
                .any(|key| old.attributes.get(key) != status.attributes.get(key))
                || self.panel == Some(Panel::Status)
                    && (old.character.name != status.character.name
                        || old.character.mate != status.character.mate)
        });
        if self.power_page == Some(PowerPage::Other)
            && sandbox_net::battle_power::other_bonus(&status) == 0
        {
            self.power_page = None;
        }
        self.status = Some(status);
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn clear(&mut self) {
        self.social_ui = Default::default();
        self.xp_dismissed = false;
        self.exp_visible = false;
        self.exp_gain = None;
        self.skills_open = false;
        self.broadcasts_open = false;
        self.path_open = false;
        self.inspect_mode = false;
        self.screen_move = false;
        self.running = true;
        self.minimap_visible = true;
        self.chat_lines = 5;
        self.tray_pages = [0; 3];
        self.selected_skill = None;
        self.selected_proficiency = None;
        self.viewed_skill = None;
        self.skills = Browse {
            category: 2,
            page: 0,
        };
        self.skills_defaulted = false;
        self.weapons = Browse::default();
        self.hotbar = crate::hotbar::Bar::default();
        self.actions_open = false;
        self.pk_menu_open = false;
        self.bag = crate::inventory_slots::Slots::default();
        self.last_item_click = None;
        self.battle_power = false;
        self.power_page = None;
        self.chat_after = 0;
        self.bank_focus = false;
        self.binding_edit = None;
        self.allocation = None;
        self.drop_confirmation = None;
        self.notices = NoticeState::default();
        self.status = None;
        self.close();
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn allocation_sent(&mut self, points: [u8; 4]) {
        if let Some(pending) = &mut self.allocation {
            pending.reserve(points);
            self.revision = self.revision.wrapping_add(1);
            return;
        }
        if let Some(s) = &self.status {
            let expected = [16, 17, 15, 14, 11].map(|k| s.attributes.get(&k).copied().unwrap_or(0));
            let mut allocation = Allocation { expected };
            allocation.reserve(points);
            self.allocation = Some(allocation);
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn set_refresh_rate(&mut self, millihertz: Option<u32>) {
        let hz = millihertz
            .filter(|&rate| rate > 0)
            .map(|rate| rate.saturating_add(500) / 1000);
        if self.refresh_hz != hz {
            self.refresh_hz = hz;
            if self.panel == Some(Panel::Settings) {
                self.revision = self.revision.wrapping_add(1);
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(&serde_json::json!({
            "bindings": self.preferences.bindings,
            "vsync": self.preferences.frames.vsync,
            "unlimited": self.preferences.frames.unlimited,
            "fps_limit": FPS_CAPS[self.preferences.frames.index],
            "music": self.preferences.music,
            "music_enabled": self.preferences.music_enabled,
            "sound": self.preferences.sound,
            "full_shadow": self.preferences.full_shadow,
            "show_names": self.preferences.show_names,
            "counter": self.preferences.counter
        }))?;
        std::fs::write(&self.prefs_path, bytes)?;
        Ok(())
    }
}
