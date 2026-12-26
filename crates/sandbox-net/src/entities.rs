//! Bounded server-owned NPC state, coalesced independently of UI event delivery.
mod housing;
mod siege;
use crate::{Result, packet::NpcInfo};
use std::collections::{BTreeMap, HashSet};

/// Conquer.exe `0x482396` removes visible actors, NPCs and floor items once
/// `|hero_x - x| >= 19 || |hero_y - y| >= 19`.
pub const OUT_OF_RANGE_DISTANCE: u16 = 19;

pub fn direction_towards(start: [u16; 2], target: [u16; 2]) -> Option<u16> {
    if start == target {
        return None;
    }
    let delta_x = f32::from(target[0]) - f32::from(start[0]);
    let delta_y = f32::from(target[1]) - f32::from(start[1]);
    if delta_x.abs() <= f32::EPSILON {
        return Some(if delta_y > 0.0 { 0 } else { 4 });
    }
    if delta_y.abs() <= f32::EPSILON {
        return Some(if delta_x > 0.0 { 6 } else { 2 });
    }
    let signed_y = delta_y * 100.0 * delta_x.signum();
    let abs_x = delta_x.abs();
    let bands = [-241.0 * abs_x, -41.0 * abs_x, 41.0 * abs_x, 241.0 * abs_x];
    let sector = if signed_y >= bands[0] && signed_y < bands[1] {
        0
    } else if signed_y >= bands[1] && signed_y < bands[2] {
        1
    } else if signed_y >= bands[2] && signed_y < bands[3] {
        2
    } else {
        3
    };
    Some(match sector {
        0 => {
            if delta_x > 0.0 {
                5
            } else {
                1
            }
        }
        1 => {
            if delta_x > 0.0 {
                6
            } else {
                2
            }
        }
        2 => {
            if delta_x > 0.0 {
                7
            } else {
                3
            }
        }
        _ => {
            if delta_y > 0.0 {
                0
            } else {
                4
            }
        }
    })
}

pub struct Entities {
    hawks: hawks::Refresh,
    left_gate: Option<siege::LeftGate>,
    attack_durations: [std::time::Duration; 4],
    local_flags: u64,
    local_position: [u16; 2],
    // Keep the clip selected at send time, even if the next attack changes weapons.
    attack_window: Option<(std::time::Instant, std::time::Duration)>,
    local_swing: Option<(
        std::time::Instant,
        crate::combat::Swing,
        std::time::Duration,
    )>,
    local_identity: u32,
    heal_skills: HashSet<u16>,
    pub(crate) attack_skills: HashSet<(u16, u16)>,
    revision: u64,
    npcs: BTreeMap<u32, NpcInfo>,
    actors: BTreeMap<u32, crate::actors::Actor>,
    // 0x4c2a08 scans players in visible insertion order, independent of snapshot order.
    visible_players: Vec<u32>,
    events: std::collections::VecDeque<(u64, std::time::Instant, crate::combat::Event)>,
    event_sequence: u64,
}
impl Default for Entities {
    fn default() -> Self {
        Self {
            hawks: Default::default(),
            left_gate: None,
            attack_durations: Default::default(),
            local_flags: 0,
            local_position: [0, 0],
            attack_window: None,
            local_swing: None,
            local_identity: 0,
            heal_skills: [1005, 1055, 1190].into_iter().collect(),
            attack_skills: HashSet::new(),
            revision: 0,
            npcs: BTreeMap::new(),
            actors: BTreeMap::new(),
            visible_players: Vec::new(),
            events: std::collections::VecDeque::new(),
            event_sequence: 0,
        }
    }
}

pub struct Snapshot {
    pub revision: u64,
    pub npcs: Vec<NpcInfo>,
    pub actors: Vec<crate::actors::Actor>,
    pub events: Vec<(u64, std::time::Instant, crate::combat::Event)>,
}
impl Entities {
    pub fn set_local_flags(&mut self, flags: u64) {
        if flags & 0x420 != 0 {
            self.local_swing = None;
        }
        // Losing a speed buff must not reopen a completed swing.
        if flags != self.local_flags && !self.attack_active(std::time::Instant::now()) {
            self.attack_window = None;
        }
        self.local_flags = flags;
    }
    pub fn set_attack_duration(&mut self, duration: std::time::Duration) {
        self.set_attack_durations([duration; 4]);
    }
    pub(crate) fn set_attack_durations(&mut self, durations: [std::time::Duration; 4]) {
        self.attack_durations = durations;
    }
    fn begin_swing(
        &mut self,
        now: std::time::Instant,
        p: &mut crate::combat::Interaction,
    ) -> std::time::Duration {
        p.swing = self
            .local_swing
            .map_or(crate::combat::Swing::First, |(at, swing, _)| {
                swing.next(now.checked_duration_since(at))
            });
        let base = self.attack_durations[p.swing as usize];
        self.local_swing = Some((now, p.swing, base));
        base
    }
    pub fn attack_active(&self, now: std::time::Instant) -> bool {
        self.attack_window.is_some_and(|(start, base)| {
            now < start + crate::combat::attack_duration(base, self.local_flags)
        })
    }
    pub fn set_local_identity(&mut self, identity: u32) {
        if self.local_identity != identity {
            self.local_swing = None;
        }
        self.local_identity = identity;
    }
    pub fn set_local_position(&mut self, position: [u16; 2]) {
        self.local_position = position;
    }
    pub fn set_heal_skills(&mut self, skills: HashSet<u16>) {
        self.heal_skills = skills;
    }
    pub fn clear(&mut self) {
        self.local_swing = None;
        self.attack_window = None;
        self.hawks = Default::default();
        self.left_gate = None;
        self.npcs.clear();
        self.actors.clear();
        self.visible_players.clear();
        self.events.clear();
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn ensure_booth(&mut self, a: crate::packet::Action, owner: String) -> Result<()> {
        // An acceptance can arrive after another vendor's actual spawn.
        if self.npcs.values().any(|n| n.x == a.x && n.y == a.y) {
            return Ok(());
        }
        if self.npcs.contains_key(&a.data) || a.data == 0 || a.facing > 7 || (a.x == 0 && a.y == 0)
        {
            return Ok(());
        }
        self.upsert(NpcInfo {
            siege_hp: None,
            impacts: Default::default(),
            identity: a.data,
            x: a.x,
            y: a.y,
            lookface: 400 + a.facing,
            kind: 14,
            sort: 0,
            name: Some(owner),
            raw: Vec::new(),
        })
    }
    pub fn upsert(&mut self, npc: NpcInfo) -> Result<()> {
        if npc.identity == 0 {
            return Err("Invalid NPC identity".into());
        }
        if self.npcs.get(&npc.identity) == Some(&npc) {
            return Ok(());
        }
        self.retire_replaced_gate(&npc);
        if npc.kind == 14 && !npc.raw.is_empty() {
            // A wire spawn supersedes a provisional mat, never another wire spawn.
            self.npcs
                .retain(|_, n| !(n.kind == 14 && n.raw.is_empty() && n.x == npc.x && n.y == npc.y));
        }
        if self.npcs.len() >= 512 && !self.npcs.contains_key(&npc.identity) {
            // Over the visibility bound: show nothing new rather than end the session.
            return Ok(());
        }
        self.npcs.insert(npc.identity, npc);
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub(crate) fn near_upgrade_npc(&self, x: u16, y: u16) -> bool {
        self.npcs
            .values()
            .any(|n| n.kind == 6 && n.x.abs_diff(x).max(n.y.abs_diff(y)) <= 20)
    }
    pub(crate) fn npc_in_range(&self, identity: u32, x: u16, y: u16) -> bool {
        self.npcs.get(&identity).is_some_and(|n| {
            n.x.abs_diff(x) < OUT_OF_RANGE_DISTANCE && n.y.abs_diff(y) < OUT_OF_RANGE_DISTANCE
        })
    }
    pub(crate) fn contains_npc(&self, identity: u32) -> bool {
        self.npcs.contains_key(&identity)
    }
    pub fn remove(&mut self, identity: u32) {
        if self.actors.remove(&identity).is_some() {
            if identity >= 1_000_000 {
                self.visible_players.retain(|&id| id != identity);
            }
            self.revision = self.revision.wrapping_add(1);
        }
        self.remove_npc(identity);
    }
    pub(crate) fn hawk(&mut self, name: &str, message: String) {
        if !name.is_empty()
            && let Some(actor) = self
                .actors
                .values_mut()
                .find(|a| a.spawn.human() && a.spawn.name() == name)
            && actor.hawk != message
        {
            actor.hawk = message;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(crate) fn remove_npc(&mut self, identity: u32) {
        self.hawks.forget(identity);
        if let Some(npc) = self.npcs.remove(&identity) {
            if npc.kind == 14
                && let Some(name) = npc.name
            {
                self.hawk(
                    name.strip_suffix("'s Booth").unwrap_or(&name),
                    String::new(),
                );
            }
            self.revision = self.revision.wrapping_add(1);
        }
    }
    /// Native `Conquer.exe 0x4c9ac5` -> `0x482396` culls out-of-range entities
    /// locally when the player leaves their 18-cell view block so corpses/actors
    /// whose remote 1010/132 despawn was out of broadcast range do not linger.
    pub fn prune_out_of_range(&mut self, hero: [u16; 2]) {
        if hero[0] == 0 || hero[1] == 0 {
            return;
        }
        let actors_before = self.actors.len();
        self.actors.retain(|_, a| {
            hero[0].abs_diff(a.position[0]) < OUT_OF_RANGE_DISTANCE
                && hero[1].abs_diff(a.position[1]) < OUT_OF_RANGE_DISTANCE
        });
        if self.actors.len() != actors_before {
            self.visible_players
                .retain(|id| self.actors.contains_key(id));
        }
        let npcs_before = self.npcs.len();
        self.npcs.retain(|_, n| {
            hero[0].abs_diff(n.x) < OUT_OF_RANGE_DISTANCE
                && hero[1].abs_diff(n.y) < OUT_OF_RANGE_DISTANCE
        });
        if self.actors.len() != actors_before || self.npcs.len() != npcs_before {
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn snapshot(&self, previous: Option<u64>) -> Option<Snapshot> {
        (previous != Some(self.revision)).then(|| Snapshot {
            revision: self.revision,
            npcs: self.npcs.values().cloned().collect(),
            actors: self.actors.values().cloned().collect(),
            events: self.events.iter().cloned().collect(),
        })
    }
    pub fn peer_rank(&mut self, identity: u32, rank: u32) {
        if let Some(actor) = self.actors.get_mut(&identity)
            && actor.spawn.human()
            && actor.nobility != rank
        {
            actor.nobility = rank;
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(crate) fn actor_team(&mut self, id: u32, leader: u32, count: u32) {
        if let Some(a) = self.actors.get_mut(&id) {
            a.team_leader = leader;
            a.team_size = count;
        }
    }
    pub(crate) fn team_candidates(&self) -> impl Iterator<Item = (u32, u32, u32)> + '_ {
        self.visible_players
            .iter()
            .filter_map(|id| self.actors.get(id))
            .filter(|a| a.spawn.flags & 0x20 == 0)
            .map(|a| (a.spawn.identity, a.team_leader, a.team_size))
    }
    pub fn actor(&self, identity: u32) -> Option<&crate::actors::Actor> {
        self.actors.get(&identity)
    }
    pub fn combat(&mut self, event: crate::combat::Event) {
        self.combat_on_map(0, event);
    }
    pub(crate) fn combat_on_map(&mut self, map: u32, mut event: crate::combat::Event) {
        let now = std::time::Instant::now();
        self.siege_damage(map, &event, now);
        if let crate::combat::Event::Pickup { actor, position } = &event
            && let Some(a) = self.actors.get_mut(actor)
            && a.motion != crate::actors::Motion::Dead
            && !a.is_ghost()
        {
            a.position = *position;
            a.from = *position;
            a.motion = crate::actors::Motion::Pickup;
            a.changed = now;
            a.sequence = a.sequence.wrapping_add(1);
        }
        if let crate::combat::Event::AttackStarted(p) = &mut event
            && p.actor == self.local_identity
        {
            let base = self.begin_swing(now, p);
            self.attack_window = Some((now, base));
        }
        if let crate::combat::Event::Interaction(p) = &mut event {
            // Action 14 posts a death on the target, even after a spell.
            if [2, 25].contains(&p.kind) {
                if p.actor == self.local_identity {
                    // MsgServer can keep attacking after the last request.
                    // Never gate movement or enqueue another request for a result.
                    use crate::combat::Event;
                    // An unpaired bow repeat launches its own arrow, even
                    // when it arrives just before the prior clip ends.
                    p.server_swing = self.local_flags & 0x420 == 0
                        && if p.kind == 25 {
                            matches!(
                                Event::previous_bow(self.events.iter(), p.actor, p.target),
                                Some((_, _, Event::Interaction(_)))
                            )
                        } else {
                            self.local_swing.is_some_and(|(at, _, base)| {
                                !base.is_zero()
                                    && now.saturating_duration_since(at)
                                        >= crate::combat::attack_duration(base, self.local_flags)
                            })
                        };
                    if p.server_swing {
                        self.begin_swing(now, p);
                    } else {
                        p.swing = self
                            .local_swing
                            .map(|(_, swing, _)| swing)
                            .unwrap_or_default();
                    }
                }
                let target_pos = self.target_position(p.target, p.position);
                if let Some(a) = self.actors.get_mut(&p.actor)
                    && a.motion != crate::actors::Motion::Dead
                    && !a.is_ghost()
                {
                    if let Some(pos) = target_pos
                        && let Some(facing) = direction_towards(a.position, pos)
                    {
                        a.facing = facing;
                    }
                    a.motion = crate::actors::Motion::Attack(p.kind);
                    if a.spawn.human() && p.actor != self.local_identity {
                        a.swing = a
                            .swing
                            .next(a.last_swing.and_then(|at| now.checked_duration_since(at)));
                        p.swing = a.swing;
                    }
                    a.last_swing = Some(now);
                    a.changed = now;
                    a.sequence = a.sequence.wrapping_add(1);
                }
            }
            if p.kind == 14
                && let Some(a) = self.actors.get_mut(&p.target)
            {
                if a.motion != crate::actors::Motion::Dead && !a.is_ghost() {
                    a.motion = crate::actors::Motion::Dead;
                    a.changed = now;
                    a.sequence = a.sequence.wrapping_add(1);
                }
                a.reset_spell_changes();
                a.spawn.health = 0;
                a.last_swing = None;
                a.attributes.insert(0, 0);
            } else if [2, 25].contains(&p.kind)
                && let Some(a) = self.actors.get_mut(&p.target)
            {
                let health = a
                    .attributes
                    .get(&0)
                    .copied()
                    .unwrap_or(u64::from(a.spawn.health));
                a.attributes
                    .insert(0, health.saturating_sub(u64::from(p.value)));
                if p.damaging_hit() {
                    a.interrupt_sit(now);
                }
            }
        }
        if let crate::combat::Event::Spell(p) = &mut event {
            let first_target = p.targets.first().map(|t| t.0).unwrap_or(0);
            // 0x4a23c8 snapshots the role, not the 1105 position words.
            // RapidFire can carry unrelated coordinates there. Keep raw intact.
            if p.skill == 8000 {
                p.position = self
                    .target_position(first_target, [0, 0])
                    .or(p.source_position)
                    .unwrap_or_default();
            }
            // SpiritHealing's 903 clip temporarily overrides the base pose.
            // Retire the caster's Sit so it cannot resume after the clip.
            if p.skill == 1190
                && p.targets.len() == 1
                && first_target == p.actor
                && let Some(caster) = self.actors.get_mut(&p.actor)
            {
                caster.interrupt_sit(now);
            }
            let target_pos = self.target_position(first_target, p.position);
            if let Some(a) = self.actors.get_mut(&p.actor)
                && a.motion != crate::actors::Motion::Dead
                && !a.is_ghost()
                && (first_target == 0 || first_target != p.actor)
                && let Some(pos) = target_pos
                && let Some(facing) = direction_towards(a.position, pos)
            {
                a.facing = facing;
            }
            let is_heal = self.heal_skills.contains(&p.skill);
            let hostile = self.attack_skills.contains(&(p.skill, p.level));
            for (target_id, value, _) in &p.targets {
                if *target_id != self.local_identity
                    && let Some(a) = self.actors.get_mut(target_id)
                    && a.motion != crate::actors::Motion::Dead
                {
                    if hostile && *target_id != p.actor && *value > 0 {
                        a.interrupt_sit(now);
                    }
                    a.apply_spell_health(
                        (self.event_sequence.wrapping_add(1), now),
                        *value,
                        is_heal,
                    );
                }
            }
        }
        if self.events.len() >= 64 {
            let own = |event: &crate::combat::Event| match event {
                crate::combat::Event::Pickup { actor, .. }
                | crate::combat::Event::PickupStarted { actor, .. } => {
                    *actor == self.local_identity
                }
                crate::combat::Event::CastStarted { actor, .. } => *actor == self.local_identity,
                crate::combat::Event::Interaction(p) | crate::combat::Event::AttackStarted(p) => {
                    p.actor == self.local_identity || p.target == self.local_identity
                }
                crate::combat::Event::Spell(p) => {
                    p.actor == self.local_identity
                        || p.targets.iter().any(|t| t.0 == self.local_identity)
                }
                crate::combat::Event::RoleEffect(p) => p.actor == self.local_identity,
            };
            // Nearby creature fights must not erase every local result between
            // UI polls. Reserve at most half the bounded history for either side.
            let local_count = self.events.iter().filter(|(_, _, e)| own(e)).count();
            let evict_local = local_count > 32 || (local_count == 32 && own(&event));
            let index = self
                .events
                .iter()
                .position(|(_, _, e)| own(e) == evict_local)
                .unwrap_or(0);
            self.events.remove(index);
        }
        self.event_sequence = self.event_sequence.wrapping_add(1);
        self.events.push_back((self.event_sequence, now, event));
        self.revision = self.revision.wrapping_add(1);
    }
    pub(crate) fn spawn_local_pet(
        &mut self,
        bytes: &[u8],
        encoding: crate::profile::TextEncoding,
    ) -> Result<()> {
        let spawn = crate::actors::Spawn::local_pet(bytes, encoding)?;
        let id = spawn.identity;
        // Keep the richer state if a visibility update reached us first.
        if !self.actors.contains_key(&id) {
            self.spawn(spawn)?;
        }
        if let Some(actor) = self.actors.get_mut(&id)
            && !actor.local_pet
        {
            actor.local_pet = true;
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn spawn(&mut self, spawn: crate::actors::Spawn) -> Result<()> {
        if self.actors.len() >= 512 && !self.actors.contains_key(&spawn.identity) {
            // Over the visibility bound: show nothing new rather than end the session.
            return Ok(());
        }
        if self
            .actors
            .get(&spawn.identity)
            .is_some_and(|a| a.matches_spawn(&spawn))
        {
            return Ok(());
        }
        let mut actor = crate::actors::Actor::new(spawn, std::time::Instant::now());
        if let Some(previous) = self.actors.get(&actor.spawn.identity) {
            actor.local_pet = previous.local_pet;
        }
        if let Some(previous) = self.actors.get(&actor.spawn.identity)
            && previous.spawn.name() == actor.spawn.name()
        {
            actor.team_leader = previous.team_leader;
            actor.team_size = previous.team_size;
            actor.hawk.clone_from(&previous.hawk);
            actor.refresh_presentation(previous);
        }
        let id = actor.spawn.identity;
        if self.actors.insert(id, actor).is_none() && id >= 1_000_000 {
            self.visible_players.push(id);
        }
        self.revision = self.revision.wrapping_add(1);
        Ok(())
    }
    pub fn walk(&mut self, bytes: &[u8]) -> Result<()> {
        crate::packet::sized(bytes, 1005, 12)?;
        if let Some(a) = self.actors.get_mut(&crate::packet::dword(bytes, 4)?) {
            a.walk(bytes, std::time::Instant::now())?;
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
    pub fn action(&mut self, action: crate::packet::Action) {
        // MsgServer 0x4658db decides the silver threshold. Conquer 0x4c1208
        // plays the effect on the resolved picker, independently of 1101.
        if action.subtype == 121 {
            if action.identity != 0
                && (action.identity == self.local_identity
                    || self.actors.contains_key(&action.identity))
            {
                self.combat(crate::combat::Event::RoleEffect(
                    crate::combat::RoleEffect {
                        actor: action.identity,
                        command: 10,
                        names: vec!["money".to_owned()],
                        raw: Vec::new(),
                    },
                ));
            }
            return;
        }
        if let Some(a) = self.actors.get_mut(&action.identity) {
            a.action(action, std::time::Instant::now());
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub fn attributes(&mut self, bytes: &[u8]) -> Result<()> {
        let batch = crate::state::decode(bytes)?;
        if let Some(a) = self.actors.get_mut(&batch.identity) {
            let flags = batch
                .updates
                .iter()
                .rev()
                .find(|(kind, _)| *kind == 26)
                .map(|(_, value)| *value);
            let form_changed = batch.updates.iter().any(|(kind, _)| *kind == 12);
            let replaces_hp = batch.updates.iter().any(|(k, _)| *k == 0);
            let mut attributes = a.attributes.clone();
            let mut maximum = a.max_health;
            for (kind, value) in batch.updates {
                if kind == 0 {
                    maximum = maximum.max(u32::try_from(value).unwrap_or(u32::MAX));
                }
                attributes.insert(kind, value);
            }
            if attributes.len() > 128 {
                return Err("Excessive actor attributes".into());
            }
            let lookface = attributes
                .get(&12)
                .map(|value| u32::try_from(*value))
                .transpose()
                .map_err(|_| "Invalid actor lookface")?;
            let hair = attributes
                .get(&27)
                .map(|value| u16::try_from(*value))
                .transpose()
                .map_err(|_| "Invalid actor hair")?;
            if replaces_hp {
                a.max_health = maximum;
                a.reset_spell_changes();
            }
            a.attributes = attributes;
            a.attribute_trailer = batch.trailer;
            if let Some(flags) = flags {
                crate::trace::line(format_args!(
                    "1017 actor={} flags={flags:#x}",
                    batch.identity
                ));
            }
            if flags.is_some() || form_changed {
                a.update_form(
                    flags.unwrap_or(a.spawn.flags),
                    lookface.unwrap_or(a.spawn.lookface),
                    std::time::Instant::now(),
                );
            }
            if let Some(value) = hair {
                a.spawn.hair = value;
            }
            if a.motion == crate::actors::Motion::Dead
                && a.spawn.flags & 0x20 == 0
                && a.attributes.get(&0).is_some_and(|hp| *hp > 0)
            {
                a.motion = crate::actors::Motion::Idle;
                a.fade_started = None;
                a.changed = std::time::Instant::now();
            }
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }
}
mod hawks;
mod market;
#[cfg(test)]
#[path = "tests/entities.rs"]
mod tests;
