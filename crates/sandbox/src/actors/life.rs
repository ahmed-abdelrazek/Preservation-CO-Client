use super::*;

#[derive(Default)]
pub(super) struct HeroLife {
    pub fallen: Option<Instant>,
    pub revived: Option<Instant>,
}
impl HeroLife {
    pub fn can_react(&self, flags: u64, received: Instant) -> bool {
        flags & 0x420 == 0 && self.revived.is_none_or(|revived| received > revived)
    }
    pub fn update(&mut self, previous: u32, current: u32, old: u64, new: u64, now: Instant) {
        if previous != current || current == 0 {
            *self = Self::default();
        }
        if current == 0 {
            return;
        }
        // The server can replace the fallen flag with ghost before revival.
        if new & 0x420 != 0 {
            if new & 0x20 != 0 {
                self.fallen.get_or_insert(now);
            }
            self.revived = None;
        } else if previous == current && old & 0x420 != 0 {
            self.fallen = None;
            self.revived = Some(now);
        }
    }
}

impl Scene {
    pub(super) fn life_pose(
        &self,
        now: Instant,
        health: u32,
        action: Action,
        model: &Character,
    ) -> Option<(Action, f32)> {
        let duration = |a| model.duration(a).as_secs_f32().max(0.001);
        if (health == 0 || self.local_flags & 0x20 != 0)
            && let Some(at) = self.life.fallen
        {
            let fall = self.player_fall(self.local_identity, model);
            let elapsed = now.saturating_duration_since(at).as_secs_f32();
            return Some(fall_sample(fall, elapsed, duration));
        }
        if health > 0
            && action == Action::Idle
            && let Some(at) = self.life.revived
        {
            let t = now.saturating_duration_since(at).as_secs_f32() / duration(Action::Revive);
            if t < 1. {
                return Some((Action::Revive, t));
            }
        }
        None
    }
}

pub(super) fn fall_sample(
    fall: Fall,
    elapsed: f32,
    duration: impl Fn(Action) -> f32,
) -> (Action, f32) {
    let air = duration(fall.air);
    if elapsed < air {
        (fall.air, elapsed / air)
    } else {
        (
            fall.landed,
            ((elapsed - air) / duration(fall.landed)).clamp(0., 1.),
        )
    }
}

#[test]
fn entering_ghost_form_does_not_play_the_revive_effect() {
    let mut scene = Scene::default();
    scene.sync_status(42, 0x20);
    scene.sync_status(42, 0x400);
    assert!(scene.life.revived.is_none());
    assert!(!scene.visuals().iter().any(|v| v.name == "bless"));
    let before = Instant::now();
    scene.sync_status(42, 0);
    assert!(!scene.life.can_react(0, before));
    assert!(scene.life.fallen.is_none());
    assert!(scene.visuals().iter().any(|v| v.name == "bless"));
}
#[test]
fn hostile_spell_before_death_cannot_stun_a_new_life() {
    let start = Instant::now();
    let mut life = HeroLife::default();
    assert!(life.can_react(0, start));
    assert!(!life.can_react(0x20, start));
    assert!(!life.can_react(0x400, start));
    life.update(42, 42, 0x420, 0, start + std::time::Duration::from_secs(1));
    assert!(!life.can_react(0, start));
    assert!(life.can_react(0, start + std::time::Duration::from_secs(2)));
}
#[test]
fn hero_keeps_directional_corpse_then_revives_once() {
    let fall = Fall::plain(Action::DeadRight, Action::CorpseRight);
    assert_eq!(fall_sample(fall, 0.25, |_| 0.5), (Action::DeadRight, 0.5));
    assert_eq!(fall_sample(fall, 2., |_| 0.5), (Action::CorpseRight, 1.));
    let mut scene = Scene::default();
    scene.sync_status(1000001, 0x20);
    let start = scene.life.fallen;
    scene.sync_status(1000001, 0x420);
    assert_eq!(scene.life.fallen, start);
    scene.sync_status(1000001, 0);
    let revive = scene.life.revived.unwrap();
    scene.sync_status(1000001, 0);
    assert_eq!(scene.life.revived, Some(revive));
    assert_eq!(
        scene.visuals().iter().filter(|v| v.name == "bless").count(),
        1
    );
    scene.sync_status(1000002, 0);
    assert!(scene.life.revived.is_none());
}
