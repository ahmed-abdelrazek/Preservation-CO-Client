use super::*;
impl App {
    pub(super) fn cast_self_skill(&mut self, skill: u16) {
        if let Some(session) = &self.session
            && let Some(m) = session.movement()
            && let Some(status) = session.status(None)
            && self.world_ui.skill_enabled_for(&status, skill)
            && session.cast_ready()
            && let Some(requirements) = self.world_ui.cast_requirements(&status, skill)
            && session
                .cast(
                    skill,
                    m.identity,
                    m.destination(),
                    self.world_ui.cast_recovery(skill),
                    requirements,
                )
                .map_err(|error| session.push_system_notice(error.to_string()))
                .is_ok()
        {
            return;
        }
        self.world_ui.restore_xp_tray();
    }
    pub(super) fn handle_credit_page(&mut self) {
        if let Err(err) = world_ui::prompt::open_credit() {
            self.front.notice = Some(err.to_string());
            self.front.edited();
        }
    }
    pub(super) fn handle_furniture(&self, id: u32) {
        if let Some(s) = &self.session
            && let Err(e) = s.remove_furniture(id)
        {
            let _ = s.push_system_notice(e.to_string());
        }
    }
    pub(super) fn handle_purchase(&mut self, revision: u64, npc: u32, item: u32, quantity: u32) {
        if let Err(e) = self
            .session
            .as_ref()
            .ok_or_else(|| "An online character is required".into())
            .and_then(|s| s.purchase(revision, npc, item, quantity))
        {
            self.front.notice = Some(e.to_string());
            self.front.edited();
        }
    }
    pub(super) fn handle_open_mall(&mut self) {
        if !self.front.online || self.session.is_none() {
            self.front.notice = Some("The Shopping Mall requires an online character.".into());
            self.front.edited();
        } else {
            self.held = false;
            self.online_goal = None;
            self.pending_pickup = None;
            self.queued_jump = None;
            if let Some(session) = &self.session {
                session.stop();
            }
            if !self
                .world_ui
                .shop(sandbox_net::items::MALL_ID, &mut self.assets)
            {
                self.front.notice = Some("The Shopping Mall catalog is unavailable.".into());
                self.front.edited();
            }
        }
    }
    pub(super) fn handle_repair(&mut self, revision: u64, npc: u32, item: u32, meteors: bool) {
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Repair requires an online character".into())
            .and_then(|s| s.repair_request(revision, npc, item, meteors));
        if let Err(error) = result {
            self.front.notice = Some(error.to_string());
            self.front.edited();
        } else {
            self.cue(audio::Ui::Repair);
        }
    }
    pub(super) fn handle_improve(&mut self, equip: u32, material: u32, uplevel: bool) {
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Improve requires an online character".into())
            .and_then(|s| s.improve_item(equip, material, uplevel));
        if let Err(error) = result {
            self.front.notice = Some(error.to_string());
            self.front.edited();
        }
    }
    pub(super) fn handle_socket(&mut self, npc: u32, requests: Vec<sandbox_net::items::Socket>) {
        if let Err(error) = self
            .session
            .as_ref()
            .ok_or_else(|| "Socketing requires an online character".into())
            .and_then(|s| s.socket(npc, &requests))
        {
            self.front.notice = Some(error.to_string());
            self.front.edited();
        } else {
            self.world_ui.close();
        }
    }
    pub(super) fn handle_enchant(&mut self, equip: u32, gem: u32) {
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Enchant requires an online character".into())
            .and_then(|s| s.enchant_item(equip, gem));
        if let Err(error) = result {
            self.front.notice = Some(error.to_string());
            self.front.edited();
        }
    }
    pub(super) fn handle_fuse(&mut self, npc: u32, items: Vec<u32>) {
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Crafting requires an online character".into())
            .and_then(|s| s.fuse_items(npc, &items));
        if let Err(error) = result {
            self.front.notice = Some(error.to_string());
            self.front.edited();
        }
    }
    pub(super) fn handle_compose(&mut self, items: Vec<u32>) {
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Compose requires an online character".into())
            .and_then(|s| s.compose_items(&items));
        if let Err(error) = result {
            self.front.notice = Some(error.to_string());
            self.front.edited();
        }
    }
    pub(super) fn handle_bank(&mut self, npc: u32, amount: u32, withdraw: bool) {
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Warehouse actions require an online character".into())
            .and_then(|s| s.warehouse_money(npc, amount, withdraw));
        if let Err(e) = result {
            self.front.notice = Some(e.to_string());
            self.front.edited();
        }
    }
    pub(super) fn handle_warehouse(&mut self, revision: u64, npc: u32, action: u8, item: u32) {
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Warehouse actions require an online character".into())
            .and_then(|s| s.warehouse_request(npc, action, item, Some(revision)));
        if let Err(e) = result {
            self.front.notice = Some(e.to_string());
            self.front.edited();
        } else if action == 0 {
            self.world_ui.warehouse(npc);
        }
    }
    pub(super) fn handle_drop(&mut self, revision: u64, identity: u32, silver: bool) {
        use std::hash::BuildHasher;
        let seed = std::collections::hash_map::RandomState::new().hash_one(identity);
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Dropping requires an online character".into())
            .and_then(|s| {
                let m = s.movement().ok_or("World is not ready")?;
                let npcs = s.npcs(None).ok_or("NPC state is not ready")?;
                let snapshot = s.status(None).ok_or("Character state is not ready")?;
                let origin = [m.location.x, m.location.y];
                let target = sandbox_net::items::drop_tile_random(origin, seed, |p| {
                    self.map.walkable([i32::from(p[0]), i32::from(p[1])])
                        && !npcs.npcs.iter().any(|n| [n.x, n.y] == p)
                        && !snapshot.ground.iter().any(|i| [i.x, i.y] == p)
                })
                .ok_or("No empty nearby tile is available")?;
                let position = sandbox_net::items::drop_position(target[0], target[1]);
                if silver {
                    s.drop_silver(revision, identity, position)
                } else {
                    s.item_request(revision, identity, 3, position)
                }
            });
        if let Err(e) = result {
            self.front.notice = Some(e.to_string());
            self.front.edited();
        }
    }
    pub(super) fn handle_shop(&mut self, revision: u64, npc: u32, item: u32, sell: bool) {
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Shop actions require an online character".into())
            .and_then(|s| s.shop_request(revision, npc, item, sell));
        if let Err(e) = result {
            self.front.notice = Some(e.to_string());
            self.front.edited();
        } else if sell {
            self.cue(audio::Ui::Sell);
        }
    }
    pub(super) fn cue(&mut self, cue: audio::Ui) {
        if let Some(audio) = &mut self.audio {
            audio.cue(cue);
        }
    }
    pub(super) fn handle_allocate(&mut self, revision: u64, points: [u8; 4]) {
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Attribute allocation requires an online character".into())
            .and_then(|s| s.allocate(revision, points));
        if let Err(e) = result {
            if matches!(e, sandbox_net::NetError::InputBusy(_)) {
                return;
            }
            self.front.notice = Some(e.to_string());
            self.front.edited();
        } else {
            self.world_ui.allocation_sent(points);
        }
    }
    pub(super) fn handle_item(&mut self, revision: u64, identity: u32, kind: u16, parameter: u32) {
        let item_kind = (kind == 4)
            .then(|| {
                self.world_ui
                    .status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == identity))
                    .map(|i| i.kind)
            })
            .flatten();
        let result = self
            .session
            .as_ref()
            .ok_or_else(|| "Item actions require an online character".into())
            .and_then(|s| s.item_request(revision, identity, kind, parameter));
        if let Err(e) = result {
            if matches!(kind, 4 | 6) && matches!(e, sandbox_net::NetError::InputBusy(_)) {
                return;
            }
            self.front.notice = Some(e.to_string());
            self.front.edited();
            return;
        }
        match (kind, parameter) {
            // Equipping into a garment slot (9) is silent natively.
            (4, 1..=8) => self.cue(audio::Ui::Equip),
            (6, _) => self.cue(audio::Ui::Unequip),
            _ => {}
        }
        if let (Some(item_kind), Some(audio)) = (item_kind, &mut self.audio) {
            audio.play_item_use(item_kind);
        }
    }
}
