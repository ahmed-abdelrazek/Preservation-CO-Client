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
    appearance_key(&actor.spawn, actor.spawn.lookface, actor.is_ghost())
}

fn appearance_key(s: &sandbox_net::actors::Spawn, lookface: u32, ghost: bool) -> String {
    format!(
        "{}:{}:{:?}:{:?}:{}:{}",
        lookface,
        ghost,
        s.equipment,
        s.colors,
        s.hair,
        if !s.human() { s.name() } else { "" }
    )
}
/// 3DEffect.ini name of the monster-kill soul orb and hero arrival glow (native 0x491eeb).
pub const SOUL_EFFECT: &str = "soul";
pub const SOUL_ARRIVAL_EFFECT: &str = "GreenGlow";

#[derive(Default)]
pub(crate) struct FlyingObjects(HashMap<(u32, u32), FlyingObject>);

struct FlyingObject {
    attachment: Option<String>,
    target: Option<String>,
}

impl FlyingObjects {
    pub(crate) fn parse(bytes: &[u8]) -> Self {
        let catalog = sandbox_data::ini::SectionCatalog::parse(bytes);
        let mut rows = HashMap::new();
        for section in catalog.sections() {
            let Some((bow, ammo)) = section.name.split_once('.') else {
                continue;
            };
            let (Ok(bow), Ok(ammo)) = (bow.parse(), ammo.parse()) else {
                continue;
            };
            if section.first("SimpleObjID") != Some("10001") {
                continue;
            }
            let effect = |key| {
                section
                    .first(key)
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && s.len() < 64 && !s.eq_ignore_ascii_case("NULL"))
                    .map(str::to_owned)
            };
            rows.insert(
                (bow, ammo),
                FlyingObject {
                    attachment: effect("EffectIndex"),
                    target: effect("TargetEffect"),
                },
            );
        }
        Self(rows)
    }

    // GameData.dll 0x10005084: exact bow/ammunition, then either wildcard.
    fn lookup(&self, bow: u32, ammo: u32) -> Option<&FlyingObject> {
        self.0
            .get(&(bow, ammo))
            .or_else(|| self.0.get(&(999999, ammo)))
            .or_else(|| self.0.get(&(bow, 999999)))
    }
}

struct BowCast {
    gear: Option<(u32, u32)>,
    lift: f32,
}

struct BowShot {
    target: u32,
    flight: Option<ArrowFlight>,
    impact: f32,
}

struct ArrowFlight {
    source: [f32; 2],
    origin: [f32; 2],
    delta: [f32; 2],
}

impl ArrowFlight {
    const LAUNCH: f32 = 0.8;
    const SPEED: f32 = 1600.;
    const START: f32 = 25.;

    fn new(p: &sandbox_net::combat::SpellEffect) -> Option<Self> {
        Self::between(p.source_position?.map(f32::from), p.position.map(f32::from))
    }

    fn between(source: [f32; 2], target: [f32; 2]) -> Option<Self> {
        let dx = target[0] - source[0];
        let dy = target[1] - source[1];
        let x = (dx - dy) * 32.;
        let y = (dx + dy) * 16.;
        let distance = x.hypot(y);
        if !distance.is_finite() || distance <= Self::START {
            return None;
        }
        // 0x4a23c8 projects the target attachment before the integer offset.
        let distance = distance.trunc();
        let ox = (x * Self::START / distance).trunc();
        let oy = ((y - 60.) * Self::START / distance).trunc() - 60.;
        Some(Self {
            source,
            origin: [ox, oy],
            delta: [x - ox, y - 60. - oy],
        })
    }

    fn with_height(mut self, lift: f32) -> Self {
        self.origin[1] -= lift;
        self.delta[1] += lift;
        self
    }

    fn impact(&self) -> f32 {
        // 0x491a08 measures between the stored endpoints via 0x4919d4.
        Self::LAUNCH + self.delta[0].hypot(self.delta[1]).trunc() / Self::SPEED
    }

    fn append(
        &self,
        out: &mut Vec<Visual>,
        actor: u32,
        start: Instant,
        count: u32,
        age: f32,
        attachment: Option<&str>,
    ) {
        let [ox, oy] = self.origin;
        let [x, y] = self.delta;
        let impact = self.impact();
        for index in 0..count {
            let offset = index as f32 * 0.15;
            if age >= impact + offset {
                continue;
            }
            let delay = Self::LAUNCH + offset;
            let mut arrow = Visual::role(
                actor,
                start,
                crate::character::CoolEffect::RAPID_ARROW.into(),
                delay,
                true,
            );
            arrow.fixed_position = Some(self.source);
            arrow.visible = age >= delay;
            // Conquer 0x4a2c03 passes 0x3f266666 for the scaled simple object.
            arrow.scale = 0.65;
            // Line01's motion turns its tip toward -Y. Undo the isometric Y compression.
            arrow.rotation = x.atan2(y * std::f32::consts::SQRT_2);
            let progress = if arrow.visible {
                ((age - delay) / (impact - Self::LAUNCH)).clamp(0., 1.)
            } else {
                0.
            };
            arrow.offset = [ox + x * progress, oy + y * progress];
            if let Some(name) = attachment {
                let mut effect = Visual::role(actor, start, name.to_owned(), delay, true);
                effect.fixed_position = arrow.fixed_position;
                effect.visible = arrow.visible;
                effect.rotation = arrow.rotation;
                effect.scale = arrow.scale;
                effect.offset = arrow.offset;
                out.push(effect);
            }
            out.push(arrow);
            // Keep one hidden entry so the worker can preload during windup.
            if age < delay {
                break;
            }
        }
    }
}

#[derive(Debug)]
struct SoulFlight {
    victim_pos: [f32; 2],
    killer: u32,
    started: Instant,
    step: u32,
    trail: [[f32; 2]; 13],
    arrived: Option<Instant>,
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
// At 75% the visible King script spans 157 px vs 198 px in the reference, so it
// is drawn at 1.25 times that, a little under the authored 100%.
pub const NOBLE_SCALE: f32 = 0.9375;

#[derive(Default)]
pub struct Scene {
    pub ghosts: Ghosts,
    terrain: HashMap<String, sandbox_data::terrain_magic::Sequence>,
    failed_terrain: HashSet<String>,
    local_identity: u32,
    pub local_flags: u64,
    local_lift: Option<Lift>,
    remote_lifts: HashMap<u32, Lift>,
    attack_speed_ended: Option<(Instant, u64)>,
    life: life::HeroLife,
    /// Native attacker delays (`ActionDelay.ini`); `None` keeps the 200 ms fallback.
    pub action_delay: Option<std::sync::Arc<sandbox_data::action_delay::Table>>,
    /// Melee impact sparks and clips (`WeaponEffect.ini`).
    pub weapon_effects: Option<std::sync::Arc<sandbox_data::weapon_effect::Catalog>>,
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
    interrupted_bless: HashSet<u32>,
    recent_sounds: HashMap<u32, (Instant, crate::audio::Prepared)>,
    pub learned: Vec<sandbox_net::combat::Skill>,
    pub effect_sounds: HashMap<String, rodio::buffer::SamplesBuffer>,
    failed_sounds: HashSet<String>,
    pub magic: Option<std::sync::Arc<sandbox_data::magic::Catalog>>,
    pub(crate) flying_objects: std::sync::Arc<FlyingObjects>,
    bow_casts: HashMap<(u64, Instant), BowCast>,
    bow_shots: HashMap<(u64, Instant), Vec<BowShot>>,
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
    impacts: std::collections::VecDeque<impacts::Impact>,
    impacts_seen: u64,
    pub records: BTreeMap<u32, Actor>,
    pub(crate) siege_tiles: BTreeMap<u32, [u16; 2]>,
    // Derived only when the worker publishes an actor snapshot.
    appearance_keys: BTreeMap<u32, String>,
    // An already visible player's unequipped body can bridge equipment loads.
    loading_bodies: BTreeMap<u32, String>,
    appearances_ready: bool,
    models: HashMap<String, Character>,
    sounds: HashMap<String, crate::audio::Prepared>,
    failed: HashSet<String>,
    job: Option<std::thread::JoinHandle<Prepared>>,
}
#[derive(Default)]
pub struct Ghosts {
    job: Option<std::thread::JoinHandle<Vec<crate::online_world::Appearance>>>,
    ready: Option<Vec<crate::online_world::Appearance>>,
}
impl Ghosts {
    pub fn texture_paths(&self) -> HashSet<String> {
        self.ready
            .iter()
            .flatten()
            .flat_map(|a| a.character.textures())
            .map(str::to_owned)
            .collect()
    }
    pub fn get(&self, lookface: u32, flags: u64) -> Option<&crate::online_world::Appearance> {
        let body = Character::ghost_body(lookface, flags)?;
        self.ready
            .as_ref()?
            .iter()
            .find(|a| a.character.body_id == body)
    }
    fn remote(&self, actor: &Actor) -> Option<&crate::online_world::Appearance> {
        let s = &actor.spawn;
        if !s.human() {
            return None;
        }
        self.get(s.lookface, s.flags)
    }
    pub fn poll(&mut self, root: &Path, renderer: &mut crate::renderer::Renderer) {
        if self.ready.is_some() {
            return;
        }
        let job = self.job.get_or_insert_with(|| {
            let root = root.to_owned();
            std::thread::spawn(move || {
                [98, 99]
                    .into_iter()
                    .filter_map(|body| {
                        crate::online_world::Appearance::ghost(&root, body)
                            .inspect_err(|e| eprintln!("Ghost preload {body}: {e}"))
                            .ok()
                    })
                    .collect()
            })
        });
        if job.is_finished() {
            let mut models = self
                .job
                .take()
                .expect("finished ghost preload")
                .join()
                .unwrap_or_default();
            for model in &mut models {
                for (path, image) in model.textures.drain(..) {
                    renderer.prepare_texture(&path, Some(image));
                }
            }
            self.ready = Some(models);
        }
    }
}
impl Scene {
    /// Native 0x4a8a52: sets the active-XP indicator window (`None` hides it). The
    /// looping effect keeps its clock while the indicator stays on.
    pub fn set_xp_fire(&mut self, remaining: Option<u32>, now: Instant) {
        self.xp_fire = remaining.map(|r| (r, self.xp_fire.map_or(now, |(_, started)| started)));
    }
    #[cfg(test)]
    fn sync_status(&mut self, local_identity: u32, local_flags: u64) {
        self.sync_role_status(local_identity, local_flags, false);
    }
    pub fn sync_role_status(
        &mut self,
        local_identity: u32,
        local_flags: u64,
        second_rebirth: bool,
    ) {
        use sandbox_net::combat::attack_accelerated;
        if self.local_identity != local_identity {
            self.attack_speed_ended = None;
        } else if attack_accelerated(self.local_flags) && !attack_accelerated(local_flags) {
            self.attack_speed_ended = Some((Instant::now(), self.local_flags));
        }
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
        if self.local_identity != local_identity {
            self.local_lift = None;
        }
        let previous = (self.local_identity == local_identity).then_some(self.local_flags);
        self.local_lift = Lift::sync(self.local_lift, previous, local_flags, Instant::now());
        self.local_identity = local_identity;
        self.local_flags = local_flags;
        let mut active = BTreeMap::new();
        for (identity, flags, reborn, since) in
            std::iter::once((local_identity, local_flags, second_rebirth, None)).chain(
                self.records
                    .values()
                    .filter(|a| a.spawn.identity != local_identity)
                    .map(|a| {
                        (
                            a.spawn.identity,
                            a.spawn.flags,
                            a.second_rebirth(),
                            Some(a.visible_since),
                        )
                    }),
            )
        {
            if identity == 0 {
                continue;
            }
            // Zero cannot be a status bit. Use it for the count-driven holder
            // so repeated snapshots preserve its clock without inventing flags.
            if reborn && active.len() < 128 {
                let value = self
                    .status_clocks
                    .get(&(identity, 0))
                    .filter(|(_, start)| since.is_none_or(|spawned| *start >= spawned))
                    .cloned()
                    .unwrap_or_else(|| {
                        (crate::weapon_effects::SECOND_REBIRTH.into(), Instant::now())
                    });
                active.insert((identity, 0), value);
            }
            let Some(catalog) = &self.status_catalog else {
                continue;
            };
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
        self.interrupted_bless
            .retain(|id| active.contains_key(&(*id, 0x4000_0000)));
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
/// playback 1, 2, 3 and runtime modes 98/99. Playback 0 records end at once, and
/// receiver 0x4e6e34 returns early when record byte +75 has bit 0x10 (Intensify).
fn shows_presentation(d: &sandbox_data::magic::Definition) -> bool {
    d.playback() != 0 && d.raw[75] & 0x10 == 0
}
/// Native 0x4e6e34 (cast action 800, RapidFire): the first target's damage is split
/// over `level + 2` hits 150 ms apart; the last one carries the remainder.
fn volley_count(level: u32) -> u32 {
    level.min(30) + 2
}

pub fn volley(total: u32, level: u32) -> Vec<(f32, u32)> {
    let count = volley_count(level);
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
    /// Victim facing saved by command 27, independent of the relative fall direction.
    facing: Option<u8>,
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
mod impacts;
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
