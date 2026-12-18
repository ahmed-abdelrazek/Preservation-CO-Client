use super::*;
impl Worker {
    pub(super) fn receive_world_packet(
        &self,
        packet: &[u8],
        character_info: &mut Option<packet::UserInfo>,
        items: &mut std::collections::BTreeMap<u32, packet::ItemInfo>,
        map: u32,
    ) -> Result<()> {
        if matches!(packet::word(packet, 2)?, 2043 | 2044) {
            return self.training_response(packet);
        }
        if packet::word(packet, 2)? == 1015 && packet.get(8) == Some(&11) {
            let (cursor, rows) = crate::guild::member_page(packet)?;
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .guild_page(cursor, rows);
        } else if packet::word(packet, 2)? == 1015
            && matches!(packet.get(8), Some(3 | 6 | 10 | 21 | 22 | 26))
        {
            let msg = crate::combat::RoleEffect::decode(packet)?;
            if msg.command == 6 {
                if let [mate] = msg.names.as_slice()
                    && let Some(hero) = character_info.as_mut().filter(|h| h.identity == msg.actor)
                {
                    self.state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .spouse(msg.actor, mate);
                    hero.mate.clone_from(mate);
                }
            } else if msg.command == 26 {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .whisper_profile(&msg.names);
            } else if msg.command == 10 {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .combat(crate::combat::Event::RoleEffect(msg));
            } else if let Some(main) = msg.names.first().filter(|s| !s.is_empty()) {
                let display = match msg.names.get(1).filter(|s| !s.is_empty()) {
                    Some(sub) => format!("{main} {sub}"),
                    None => main.clone(),
                };
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .guild_string(msg.command, msg.actor, display);
            }
        } else if packet::word(packet, 2)? == 1022 {
            let interaction = crate::combat::Interaction::decode(packet)?;
            if interaction.kind == 8 {
                let name = self
                    .entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .actor(interaction.actor)
                    .filter(|a| a.spawn.human())
                    .map(|a| a.spawn.name().to_owned());
                if let Some(name) = name {
                    self.state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .proposal(interaction.actor, interaction.target, &name);
                }
                return Ok(());
            }
            if interaction.kind == 14 {
                crate::trace::line(format_args!(
                    "1022 die actor={} target={}",
                    interaction.actor, interaction.target
                ));
            }
            if interaction.kind == 14 {
                let mut movement = self.movement.lock().map_err(|_| "Movement lock failed")?;
                if movement
                    .snapshot
                    .is_some_and(|s| s.identity == interaction.target)
                {
                    movement.invalidate_input();
                    drop(movement);
                    cancel_attacks(&self.repeat, &self.commands);
                    self.chase.lock().map_err(|_| "Chase lock failed")?.take();
                }
            }
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .combat(&interaction);
            self.entities
                .lock()
                .map_err(|_| "Entity state lock failed")?
                .combat_on_map(map, crate::combat::Event::Interaction(interaction));
        } else if packet::word(packet, 2)? == 1105 {
            let mut spell = crate::combat::SpellEffect::decode(packet)?;
            {
                let mut movement = self.movement.lock().map_err(|_| "Movement lock failed")?;
                if movement.snapshot.is_some_and(|m| m.identity == spell.actor) {
                    spell.source_position = movement.snapshot.map(|m| m.destination());
                    movement.clear_social();
                }
            }
            let mut entities = self
                .entities
                .lock()
                .map_err(|_| "Entity state lock failed")?;
            if spell.source_position.is_none() {
                spell.source_position = entities.actor(spell.actor).map(|a| a.position);
            }
            entities.combat_on_map(map, crate::combat::Event::Spell(spell));
        } else if packet::word(packet, 2)? == 1025 {
            let proficiency = crate::combat::Proficiency::decode(packet)?;
            crate::trace::line(format_args!(
                "1025 proficiency id={} level={} exp={}",
                proficiency.identity, proficiency.level, proficiency.experience
            ));
            self.state
                .lock()
                .map_err(|_| "Character lock failed")?
                .proficiency(proficiency)?;
        } else if packet::word(packet, 2)? == 1103 {
            let skill = crate::combat::Skill::decode(packet)?;
            crate::trace::line(format_args!(
                "1103 skill id={} level={} exp={}",
                skill.identity, skill.level, skill.experience
            ));
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .skill(skill)?;
        } else if packet::word(packet, 2)? == 1104 {
            let flush = crate::combat::FlushExp::decode(packet)?;
            crate::trace::line(format_args!(
                "1104 flush_exp action={} id={} exp={}",
                flush.action, flush.identity, flush.experience
            ));
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .flush_exp(flush);
        } else if packet::word(packet, 2)? == 1017 {
            self.world_attributes(map, packet)?;
            let mut state = self
                .state
                .lock()
                .map_err(|_| "Character state lock failed")?;
            state.receive(packet)?;
            let leveled = state.take_level_up();
            if leveled {
                // Server-confirmed rise: the native client prints StrRes 100035 and runs
                // the effect locally (0x4a8902); a full message list is not fatal.
                let _ = state.message(crate::state::LEVEL_UP_MESSAGE.to_owned());
            }
            if let Some(snapshot) = state.snapshot() {
                *character_info = Some(snapshot.character);
            }
            drop(state);
            if leveled && let Some(identity) = character_info.as_ref().map(|c| c.identity) {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .combat(crate::combat::Event::RoleEffect(
                        crate::combat::RoleEffect {
                            actor: identity,
                            command: 10,
                            names: vec![crate::state::LEVEL_UP_EFFECT.to_owned()],
                            raw: Vec::new(),
                        },
                    ));
            }
        } else if matches!(packet::word(packet, 2)?, 2065..=2067) {
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .guide_packet(packet)?;
        } else if packet::word(packet, 2)? == 2064 {
            if packet::word(packet, 4)? == 3
                && character_info
                    .as_ref()
                    .is_some_and(|c| Some(c.identity) != packet::dword(packet, 8).ok())
            {
                if let Some(peer) = crate::battle_power::Nobility::decode(packet)? {
                    self.entities
                        .lock()
                        .map_err(|_| "Entity lock failed")?
                        .peer_rank(peer.identity, peer.bonus);
                }
            } else {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .nobility(packet)?;
                if packet::word(packet, 4)? == 1
                    && let Ok(mut q) = self.commands.lock()
                    && q.len() < 16
                {
                    q.push_back(crate::nobility::Request::Page(0).encode()?.into());
                }
            }
        } else if packet::word(packet, 2)? == 2031
            && packet.len() == 16
            && packet::word(packet, 12)? == 5
            && matches!(packet::word(packet, 14)?, 25 | 26)
        {
            let m = self
                .movement
                .lock()
                .map_err(|_| "Movement lock failed")?
                .snapshot;
            let mut d = self.dialog.lock().map_err(|_| "Dialog lock failed")?;
            d.placement = None;
            let face = packet::dword(packet, 8)?;
            if let Some(m) = m
                && let Ok(lookface) = u16::try_from(face)
                && lookface >= 10
                && lookface % 10 <= 7
                && m.step.is_none()
            {
                d.placement = Some(crate::dialog::Placement {
                    lookface,
                    kind: packet::word(packet, 14)?,
                    epoch: m.epoch,
                    origin: m.destination(),
                    sent: m.sent,
                });
            }
        } else if packet::word(packet, 2)? == 2031
            && packet.len() == 16
            && packet::word(packet, 12)? == 2
        {
            let id = packet::dword(packet, 4)?;
            self.entities
                .lock()
                .map_err(|_| "Entity lock failed")?
                .remove_npc(id);
            self.dialog
                .lock()
                .map_err(|_| "Dialog lock failed")?
                .forget_npc(id);
            let mut state = self.state.lock().map_err(|_| "Character lock failed")?;
            if state.booth.open && state.booth.booth_id == id {
                state.set_booth(0, false, String::new());
            }
        } else if packet::word(packet, 2)? == 2032 {
            self.dialog
                .lock()
                .map_err(|_| "Dialog state lock failed")?
                .receive(crate::dialog::Message::decode(packet)?)?;
        } else if packet::word(packet, 2)? == 1014 {
            let spawn = crate::actors::Spawn::decode(packet)?;
            if character_info
                .as_ref()
                .is_none_or(|c| c.identity != spawn.identity)
            {
                let guild = spawn.human().then_some(spawn.guild);
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .spawn(spawn)?;
                if let Some(id) = guild
                    && self
                        .state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .request_guild_name(id)
                {
                    self.send(crate::guild::SyndicatePacket::encode(6, id, None)?)?;
                }
            }
        } else if packet::word(packet, 2)? == 1005 {
            self.entities
                .lock()
                .map_err(|_| "Entity state lock failed")?
                .walk(packet)?;
            self.prune_out_of_range()?;
        } else if packet::word(packet, 2)? == 2030
            || (packet::word(packet, 2)? == 1109
                && packet::NpcInfo::extended_kind(packet::word(packet, 22)?))
        {
            let npc = packet::NpcInfo::decode(packet)?;
            let (id, x, y) = (npc.identity, npc.x, npc.y);
            let gate = map == 1038 && npc.kind == 26;
            if map == 1038 && npc.kind == 10 {
                self.dialog
                    .lock()
                    .map_err(|_| "Dialog lock failed")?
                    .pole_update(&npc);
            }
            let mut entities = self
                .entities
                .lock()
                .map_err(|_| "Entity state lock failed")?;
            let displaced = entities.displaced_guild(map, &npc);
            entities.world_npc(map, npc)?;
            if gate && let Some(face) = entities.gate_face(id) {
                drop(entities);
                self.dialog
                    .lock()
                    .map_err(|_| "Dialog lock failed")?
                    .gate_update(id, x, y, face);
            } else if let Some(owner) = displaced {
                drop(entities);
                // The winner got a fund update in the lab. The losing guild
                // needed a refresh. Never estimate the transfer from damage.
                let ours = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .snapshot()
                    .and_then(|s| s.guild)
                    .is_some_and(|g| g.name.as_ref() == Some(&owner));
                if ours {
                    self.send(crate::guild::SyndicatePacket::encode(12, 0, None)?)?;
                }
            }
        } else if packet::word(packet, 2)? == 1106 {
            let query = self
                .state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .guild(crate::guild::Guild::decode(packet)?);
            if let Some(guild_id) = query {
                self.send(crate::guild::SyndicatePacket::encode(6, guild_id, None)?)?;
            }
        } else if packet::word(packet, 2)? == 1016 {
            let weather = packet::Weather::decode(packet)?;
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .set_weather(weather);
        } else if packet::word(packet, 2)? == 1019 {
            let pkt = crate::friends::FriendPacket::decode(packet)?;
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .apply_friend(pkt);
        } else if packet::word(packet, 2)? == 2033 {
            let info = crate::friends::FriendInfo::decode(packet)?;
            let guild = info.guild_id;
            let query = {
                let mut state = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?;
                state.apply_friend_info(info);
                guild != 0 && state.request_guild_name(guild)
            };
            if query {
                self.send(crate::guild::SyndicatePacket::encode(6, guild, None)?)?;
            }
        } else if packet::word(packet, 2)? == 2048 {
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .equip_lock_update(packet)?;
        } else if packet::word(packet, 2)? == 2046 {
            let pkt = crate::friends::TradeBuddyPacket::decode(packet)?;
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .apply_trade_buddy(pkt);
        } else if packet::word(packet, 2)? == 2045 {
            packet::sized(packet, 2045, 20)?;
            match packet::word(packet, 4)? {
                0 | 2 => self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .set_team_auto(true, packet[8] != 0),
                1 => self
                    .entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .actor_team(
                        packet::dword(packet, 8)?,
                        packet::dword(packet, 12)?,
                        packet::dword(packet, 16)?,
                    ),
                _ => {}
            }
        } else if packet::word(packet, 2)? == 1023 {
            let pkt = crate::team::TeamPacket::decode(packet)?;
            let sender_name = self
                .entities
                .lock()
                .ok()
                .and_then(|e| e.actor(pkt.player_id).map(|a| a.spawn.name().to_owned()));
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .apply_team(pkt, sender_name);
        } else if packet::word(packet, 2)? == 1026 {
            let pkt = crate::team::TeamMemberPacket::decode(packet)?;
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .apply_team_members(pkt);
        } else if packet::word(packet, 2)? == 1056 {
            let pkt = crate::trade::TradePacket::decode(packet)?;
            let partner = self.entities.lock().ok().and_then(|e| {
                e.actor(pkt.param).map(|a| {
                    (
                        a.spawn.name().to_owned(),
                        a.spawn.level,
                        a.nobility,
                        a.spawn.lookface,
                    )
                })
            });
            let mut state = self
                .state
                .lock()
                .map_err(|_| "Character state lock failed")?;
            state.apply_trade(pkt, partner.as_ref().map(|p| p.0.clone()));
            if pkt.action == 3
                && let Some((_, level, rank, look)) = partner
            {
                state.trade.level = level;
                state.trade.partner_rank = rank;
                state.trade.partner_look = look;
            }
        } else if packet::word(packet, 2)? == 1107 {
            let mut pkt = crate::guild::SyndicatePacket::decode(packet)?;
            if matches!(pkt.action, 1 | 2) {
                pkt.name = self
                    .entities
                    .lock()
                    .ok()
                    .and_then(|e| e.actor(pkt.param).map(|a| a.spawn.name().to_owned()));
            }
            let id = pkt.param;
            let added = matches!(pkt.action, 7 | 9);
            let query = {
                let mut state = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?;
                state.apply_syndicate(pkt);
                added && state.request_relation_name(id)
            };
            if query {
                self.send(crate::guild::SyndicatePacket::encode(6, id, None)?)?;
            }
        } else if packet::word(packet, 2)? == 1108 {
            let item = crate::booth::BoothItem::decode(packet)?;
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .apply_booth_item(item);
        } else if packet::word(packet, 2)? == 1101 {
            let item = crate::ground::Item::decode(packet)?;
            crate::trace::line(format_args!(
                "1101 action={} id={} kind={} at {},{}",
                item.action, item.identity, item.kind, item.x, item.y
            ));
            if item.action == 3 {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .combat(crate::combat::Event::Pickup {
                        actor: item.identity,
                        position: [item.x, item.y],
                    });
            }
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .ground(item)?;
        } else if packet::word(packet, 2)? == 1102 {
            self.state
                .lock()
                .map_err(|_| "Character state lock failed")?
                .storage(packet)?;
        } else if packet::word(packet, 2)? == 1009 {
            let action = crate::items::Action::decode(packet)?;
            if action.kind == 27 {
                self.telemetry
                    .lock()
                    .map_err(|_| "Telemetry lock failed")?
                    .ping(action, Instant::now());
            } else {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .item_action(action)?;
            }
        } else if packet::word(packet, 2)? == 1008 {
            if map == 700
                && packet.len() == 48
                && self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .lottery_duplicate(packet)
            {
                return Ok(());
            }
            let item = packet::ItemInfo::decode(packet)?;
            // Initial add/update records only. Observe-other-player records
            // must not become the local character's equipment.
            if [1, 3].contains(&item.mode) {
                let lookup = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .receive_owned_item(item.clone())?;
                if let Some(request) = lookup {
                    self.send(request)?;
                }
                if item.identity == 0 || item.kind == 0 {
                    return Err("Invalid item identity/type".into());
                }
                if items.len() >= 512 && !items.contains_key(&item.identity) {
                    return Err("Initial inventory exceeds bounded capacity".into());
                }
                items.insert(item.identity, item);
            } else if item.mode == 2 {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .trade_partner_item(item);
            } else if item.mode == 4 {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .inspected_item(item);
            }
        }
        // Other valid packet kinds are counted, never interpreted as a
        // fabricated successful world/creation transition.
        Ok(())
    }
}
