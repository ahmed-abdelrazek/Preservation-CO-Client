//! Display-only combat for saved scenes. No socket, hit resolution or rewards.
use super::*;
use sandbox_net::combat::{Event, Interaction, SpellEffect};

fn push_cue(events: &mut Vec<(u64, Instant, Event)>, now: Instant, cue: Event) {
    let sequence = events.last().map_or(1, |e| e.0.wrapping_add(1));
    if events.len() >= 64 {
        events.remove(0);
    }
    events.push((sequence, now, cue));
}

impl App {
    pub(super) fn check_preview_combat(&mut self) -> Result<()> {
        if !self.snapshot_preview() || !self.world_ready {
            return Err("Missing offline preview".into());
        }
        let origin = self.player.cell();
        let target = self
            .npcs
            .actors
            .records
            .values()
            .filter(|a| !a.spawn.human() && self.world_ui.attack_target(a))
            .min_by_key(|a| {
                (origin[0] - i32::from(a.position[0]))
                    .abs()
                    .max((origin[1] - i32::from(a.position[1])).abs())
            })
            .map(|a| a.spawn.identity);
        let Some(target) = target else {
            println!("No recorded creature for the attack preview");
            return Ok(());
        };
        self.npcs
            .actors
            .sync_role_status(self.npcs.local_identity, self.local_flags(), false);
        self.begin_preview_attack(target);
        for _ in 0..1024 {
            if !self.player.moving() {
                break;
            }
            self.player.tick(&self.map, 0.25);
        }
        self.update_preview_attack();
        let Some((_, start, Event::AttackStarted(cue))) = self.npcs.actors.events.last() else {
            println!("No reachable preview target");
            return Ok(());
        };
        let pose = self.player.pose();
        let (action, _, _) = self.npcs.actors.hero_combat_pose(
            pose.action,
            pose.progress,
            pose.position,
            pose.facing,
            &self.character,
            false,
            self.character.health,
            *start,
        );
        if action != Action::Attack || cue.target != target || self.pending_attack.is_some() {
            return Err("Offline attack did not resolve to one hero swing".into());
        }
        println!("Offline attack OK: approach and single hero swing");
        Ok(())
    }

    pub(super) fn snapshot_preview(&self) -> bool {
        !self.front.online && self.session.is_none() && self.npcs.revision.is_some()
    }

    fn preview_target(&self, target: u32) -> Option<([i32; 2], i32, bool)> {
        let actor = self.npcs.actors.records.get(&target)?;
        let items = self
            .world_ui
            .status
            .as_ref()
            .map_or(&[][..], |s| s.items.as_slice());
        let bow = items.iter().any(|i| i.slot == 4 && i.kind / 1000 == 500);
        let reach = self
            .world_ui
            .catalog
            .attack_reach(items)
            .clamp(1, sandbox_net::chase::MAXIMUM_REACH);
        self.world_ui.attack_target(actor).then_some((
            actor.position.map(i32::from),
            reach.into(),
            bow,
        ))
    }

    pub(super) fn begin_preview_attack(&mut self, target: u32) {
        let Some((tile, reach, _)) = self.preview_target(target) else {
            return;
        };
        self.cancel_auto_path();
        self.preview_repeat = self.modifiers.control_key();
        self.pending_attack = Some(target);
        self.player.approach_preview(&self.map, tile, reach);
    }

    pub(super) fn update_preview_attack(&mut self) {
        if !self.snapshot_preview()
            || !self.focused
            || self.front.page != frontend::Page::World
            || self.front.has_modal()
            || self.world_ui.modal()
            || self.is_dead()
        {
            self.cancel_attack_intent();
            return;
        }
        if self.player.moving() || self.attack_animating() {
            return;
        }
        let Some(target) = self.pending_attack.take() else {
            return;
        };
        let Some((tile, reach, bow)) = self.preview_target(target) else {
            return;
        };
        let cell = self.player.cell();
        if (0..2).any(|i| (cell[i] - tile[i]).abs() > reach) {
            return;
        }
        self.player.face(tile);
        let now = Instant::now();
        let swing = self
            .npcs
            .actors
            .events
            .iter()
            .rev()
            .find_map(|(_, at, event)| match event {
                Event::AttackStarted(p) if p.actor == self.npcs.local_identity => {
                    Some(p.swing.next(now.checked_duration_since(*at)))
                }
                _ => None,
            })
            .unwrap_or_default();
        let cue = Event::AttackStarted(Interaction {
            swing,
            server_swing: false,
            actor: self.npcs.local_identity,
            target,
            position: tile.map(|v| v as u16),
            kind: if bow { 25 } else { 2 },
            timestamp: 0,
            value: 0,
            extra: 0,
            raw: Vec::new(),
        });
        push_cue(&mut self.npcs.actors.events, now, cue);
        if self.preview_repeat {
            self.pending_attack = Some(target);
        }
    }

    pub(super) fn preview_skill(&mut self, skill: u16) {
        if self.is_dead()
            || self.player.moving()
            || self.attack_animating()
            || !self.world_ui.skill_enabled(skill)
        {
            return;
        }
        let Some(renderer) = &self.renderer else {
            return;
        };
        let Some(level) = self
            .world_ui
            .status
            .as_ref()
            .and_then(|s| s.skills.iter().find(|m| m.identity == skill))
            .map(|m| m.level)
        else {
            return;
        };
        if self.npcs.actors.events.iter().rev().any(|(_, start, event)| {
            matches!(event, Event::CastStarted { skill: last, .. } if start.elapsed() < self.world_ui.cast_recovery(*last))
        }) { return; }
        let scene = renderer::Scene {
            map: &self.map,
            character: &self.character,
            portrait_character: None,
            player: &self.player.pose(),
            npcs: &self.npcs,
        };
        let target = renderer.skill_actor_at(scene, self.cursor, skill, self.world_ui.pk_mode());
        let Some([x, y]) = renderer.cursor_tile(&self.map, self.cursor) else {
            return;
        };
        let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) else {
            return;
        };
        let actor = self.npcs.local_identity;
        let source = self.player.cell().map(|v| v as u16);
        let Ok((_, position)) = self.world_ui.cast_target(
            skill,
            (actor, source),
            target.and_then(|id| self.npcs.actors.records.get(&id)),
            renderer.hero_at(self.cursor),
            [x, y],
            None,
        ) else {
            return;
        };
        self.cancel_attack_intent();
        self.held = false;
        self.queued_jump = None;
        if position != source {
            self.player.face(position.map(i32::from));
        }
        let now = Instant::now();
        let events = &mut self.npcs.actors.events;
        push_cue(
            events,
            now,
            Event::CastStarted {
                actor,
                skill,
                level,
            },
        );
        // Only the caster and ground presentation. No invented target results.
        push_cue(
            events,
            now,
            Event::Spell(SpellEffect {
                actor,
                position,
                skill,
                level,
                source_position: Some(source),
                targets: Vec::new(),
                raw: Vec::new(),
            }),
        );
    }
}

#[test]
fn preview_cues_keep_bounded_order_even_when_the_clock_is_shared() {
    let now = Instant::now();
    let mut events = Vec::new();
    for _ in 0..100 {
        push_cue(
            &mut events,
            now,
            Event::CastStarted {
                actor: 1,
                skill: 1000,
                level: 0,
            },
        );
    }
    assert_eq!(events.len(), 64);
    assert_eq!(events[0].0, 37);
    assert_eq!(events[63].0, 100);
}
