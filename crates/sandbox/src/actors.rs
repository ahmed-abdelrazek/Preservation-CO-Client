//! Server actors with worker-prepared appearances and presentation-only motion.
use crate::{
    action::{Action, Flight},
    assets::Assets,
    character::Character,
};
use sandbox_net::actors::{Actor, Motion};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
    time::Instant,
};

fn key(actor: &Actor) -> String {
    let s = &actor.spawn;
    format!(
        "{}:{}:{:?}:{:?}:{}:{}",
        s.lookface,
        actor.is_ghost(),
        s.equipment,
        s.colors,
        s.hair,
        if !s.human() { s.name() } else { "" }
    )
}
/// 3DEffect.ini name of the monster-kill soul orb and hero arrival glow (native 0x491eeb).
pub const SOUL_EFFECT: &str = "soul";
pub const SOUL_ARRIVAL_EFFECT: &str = "GreenGlow";

#[derive(Clone, Copy, Debug)]
struct SoulFlight {
    victim_pos: [f32; 2],
    killer: u32,
    started: Instant,
}
type Prepared = Vec<(String, Result<(Character, crate::audio::Prepared), String>)>;
type PreparedEffects = (
    Vec<(String, Result<crate::character::CoolEffect, String>)>,
    Vec<(String, Result<rodio::buffer::SamplesBuffer, String>)>,
    Vec<(
        String,
        Result<sandbox_data::terrain_magic::Sequence, String>,
    )>,
);
pub struct Visual {
    pub actor: u32,
    pub started: Instant,
    pub name: String,
    pub delay: f32,
    pub looping: bool,
    pub fixed_position: Option<[f32; 2]>,
    pub offset: [f32; 2],
    pub rotation: f32,
    /// Optional 2D screen-pixel trajectory history (head at index 0) for moving
    /// effects such as `soul/1.c3` whose native `SHAP` strip records flight path.
    pub trail: Vec<[f32; 2]>,
    pub trail_texture: Option<String>,
    /// False once a projectile has arrived: it keeps its name so the asset worker
    /// still prepares the effect, but nothing is drawn.
    pub visible: bool,
    pub scale: f32,
    /// The active-XP indicator (`KOfire01`): its remaining window in milliseconds.
    /// It is drawn at a screen position derived from it, not at a map tile.
    pub xp_fire: Option<u32>,
}
impl Visual {
    fn role(actor: u32, started: Instant, name: String, delay: f32, looping: bool) -> Self {
        Self {
            actor,
            started,
            name,
            delay,
            looping,
            fixed_position: None,
            offset: [0.; 2],
            rotation: 0.,
            trail: Vec::new(),
            trail_texture: None,
            visible: true,
            scale: 1.,
            xp_fire: None,
        }
    }
}
// At unit scale the visible King script spans 157 px vs 198 px in the reference.
pub const NOBLE_SCALE: f32 = 1.25;

#[derive(Default)]
pub struct Scene {
    terrain: HashMap<String, sandbox_data::terrain_magic::Sequence>,
    failed_terrain: HashSet<String>,
    local_identity: u32,
    pub local_flags: u64,
    life: life::HeroLife,
    /// Native attacker delays (`ActionDelay.ini`); `None` keeps the 200 ms fallback.
    pub action_delay: Option<std::sync::Arc<sandbox_data::action_delay::Table>>,
    /// The hero as an attacker: the facts the native delay key reads.
    pub hero_attacker: Attacker,
    /// Active-XP indicator window and the clock its looping effect started on.
    xp_fire: Option<(u32, Instant)>,
    pub status_catalog: Option<std::sync::Arc<sandbox_data::status_effect::Catalog>>,
    pub hero_lookface: u32,
    pub guild_names: BTreeMap<u32, String>,
    noble_started: BTreeMap<u32, Instant>,
    pub noble_effects: BTreeMap<u32, (&'static str, Instant)>,
    status_clocks: BTreeMap<(u32, u64), (String, Instant)>,
    recent_sounds: HashMap<u32, (Instant, crate::audio::Prepared)>,
    pub learned: Vec<sandbox_net::combat::Skill>,
    pub effect_sounds: HashMap<String, rodio::buffer::SamplesBuffer>,
    failed_sounds: HashSet<String>,
    pub magic: Option<std::sync::Arc<sandbox_data::magic::Catalog>>,
    pub effects: HashMap<String, crate::character::CoolEffect>,
    /// 3D effect names the HUD (status icons) needs loaded alongside actor effects.
    pub extra_effects: Vec<String>,
    failed_effects: HashSet<String>,
    effect_job: Option<std::thread::JoinHandle<PreparedEffects>>,
    pub events: Vec<(u64, Instant, sandbox_net::combat::Event)>,
    /// Hero hit reactions dropped at receipt (native 0x4be685 posts the command
    /// only when the hero is idle); they never appear later when a step ends.
    suppressed: HashSet<u64>,
    intake_seen: u64,
    missiles: HashMap<(u64, Instant), missiles::Track>,
    map_pulse: map_pulse::Pulse,
    spell_stun_triggered: HashMap<u64, u32>,
    /// Native 0x4b53fc fall direction (1 behind, 2 front, 3/4 sides) per victim,
    /// fixed when the kill is received.
    deaths: HashMap<u32, Death>,
    souls: Vec<SoulFlight>,
    /// Value of the last damaging hit received per creature (native role+0xdac).
    last_damage: HashMap<u32, u32>,
    deaths_seen: u64,
    pub records: BTreeMap<u32, Actor>,
    pub(crate) siege_tiles: BTreeMap<u32, [u16; 2]>,
    // Derived only when the worker publishes an actor snapshot.
    appearance_keys: BTreeMap<u32, String>,
    appearances_ready: bool,
    models: HashMap<String, Character>,
    sounds: HashMap<String, crate::audio::Prepared>,
    failed: HashSet<String>,
    job: Option<std::thread::JoinHandle<Prepared>>,
}
impl Scene {
    /// Native 0x4a8a52: sets the active-XP indicator window (`None` hides it). The
    /// looping effect keeps its clock while the indicator stays on.
    pub fn set_xp_fire(&mut self, remaining: Option<u32>, now: Instant) {
        self.xp_fire = remaining.map(|r| (r, self.xp_fire.map_or(now, |(_, started)| started)));
    }
    pub fn sync_status(&mut self, local_identity: u32, local_flags: u64) {
        if self.local_identity != local_identity
            || (self.local_flags & 0x420 != 0 && local_flags & 0x420 == 0)
        {
            self.deaths.remove(&self.local_identity);
        }
        self.life.update(
            self.local_identity,
            local_identity,
            self.local_flags,
            local_flags,
            Instant::now(),
        );
        self.local_identity = local_identity;
        self.local_flags = local_flags;
        let Some(catalog) = &self.status_catalog else {
            return;
        };
        let mut active = BTreeMap::new();
        for (identity, flags) in std::iter::once((local_identity, local_flags)).chain(
            self.records
                .values()
                .map(|a| (a.spawn.identity, a.spawn.flags)),
        ) {
            if identity == 0 {
                continue;
            }
            for (mask, name) in &catalog.effects {
                if flags & mask != 0 && active.len() < 128 {
                    let value = self
                        .status_clocks
                        .get(&(identity, *mask))
                        .cloned()
                        .unwrap_or_else(|| (name.clone(), Instant::now()));
                    active.insert((identity, *mask), value);
                }
            }
        }
        self.status_clocks = active;
    }
}
pub struct Pose {
    pub position: [f32; 2],
    pub height: f32,
    pub facing: f32,
    pub action: Action,
    pub progress: Option<f32>,
}
/// Whether a received 1105 spell has any presentation. Native 0x491e6e dispatches only
/// playback 1, 2, 3 (and the unreachable 98/99): playback 0 records end at once, and
/// receiver 0x4e6e34 returns early when record byte +75 has bit 0x10 (Intensify).
fn shows_presentation(d: &sandbox_data::magic::Definition) -> bool {
    d.playback() != 0 && d.raw[75] & 0x10 == 0
}
/// Native 0x4e6e34 (cast action 800, RapidFire): the first target's damage is split
/// over `level + 2` hits 150 ms apart; the last one carries the remainder.
pub fn volley(total: u32, level: u32) -> Vec<(f32, u32)> {
    let count = level.min(30) + 2;
    let share = total / count;
    (0..count)
        .map(|k| {
            let value = if k == count - 1 {
                total - (count - 1) * share
            } else {
                share
            };
            (k as f32 * 0.15, value)
        })
        .collect()
}
/// What the native delay key reads from an attacker (0x4b5351).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attacker {
    /// Role lookface; the key uses its last digit (role+0x40 is `lookface % 1000`).
    pub lookface: u32,
    /// Right- and left-hand item kinds (0 when empty).
    pub right: u32,
    pub left: u32,
}
/// A received kill's presentation, fixed when it arrives.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Death {
    /// Native fall direction (0x4b53fc): 0 unknown, 1..4.
    direction: u8,
    flight: Option<FlightPlan>,
    /// Milliseconds between the kill packet and the fall starting (command 27 delay).
    delay_ms: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct FlightPlan {
    air: Action,
    landed: Action,
    from: [u16; 2],
    to: [u16; 2],
}
/// What a dying actor plays: the fall clip, the clip it holds afterwards, and the
/// tiles the body travels over the fall clip when it is thrown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub air: Action,
    pub landed: Action,
    pub travel: Option<([f32; 2], [f32; 2])>,
    /// Seconds between the kill packet and the fall clip starting.
    pub delay: f32,
}
impl Fall {
    const fn plain(air: Action, landed: Action) -> Self {
        Self {
            air,
            landed,
            travel: None,
            delay: 0.2,
        }
    }
}
/// A server-confirmed level rise of the local character: the role effect the worker
/// emits for it (native 0x4a8902 runs it locally, not from a server effect packet).
pub fn is_local_level_up(event: &sandbox_net::combat::Event, local: u32) -> bool {
    matches!(event, sandbox_net::combat::Event::RoleEffect(p)
        if local != 0
            && p.actor == local
            && p.names.iter().any(|name| name == sandbox_net::state::LEVEL_UP_EFFECT))
}

mod combat_poses;
mod life;
mod map_pulse;
mod missiles;
pub(crate) mod nobility;
mod preparation;
mod reactions;
mod visuals;
use motion::*;
mod motion;
pub use validation::check_assets;
#[cfg(feature = "dev-checks")]
pub use validation::export_pickup;
#[cfg(test)]
#[path = "tests/actors.rs"]
mod tests;
mod validation;
