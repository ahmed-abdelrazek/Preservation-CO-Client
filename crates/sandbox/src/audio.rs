// Source: @digitalm1nd on x.com / _dek on Discord - Preservation Conquer project - https://discord.gg/CvKPXEHYRY
use crate::{
    action::Action,
    assets::{Assets, Result},
    character::Character,
    movement::Player,
};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Source, buffer::SamplesBuffer};
use sandbox_data::audio::{ActionSoundCatalog, ActionSoundKey};
use std::{
    collections::HashMap,
    io::Cursor,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// Named by Conquer.exe but absent from the supplied 5065 install, so the
/// original is silent there too. They still play if an install provides them.
const NOT_SHIPPED: [&str; 4] = [
    "sound/Open.wav",
    "sound/window_close.wav",
    "sound/leaf.wav",
    "sound/worm.wav",
];

/// Load one optional shared cue, keeping quiet about the known absences.
fn optional_clip(assets: &mut Assets, path: &str) -> Option<SamplesBuffer> {
    assets
        .read(path)
        .and_then(decode_audio_bytes)
        .map_err(|e| {
            if !NOT_SHIPPED.contains(&path) {
                eprintln!("Audio: {path}: {e}");
            }
        })
        .ok()
}

/// How long to wait before looking for an output device again after losing one.
const RETRY: Duration = Duration::from_secs(3);

/// The effects slider as amplitude. NDSound.dll 0x10001ed0 takes off 0.5 dB a
/// step below full, and 0x100055f0 plays nothing below 20.
pub(crate) fn effects_gain(slider: f32) -> f32 {
    let value = (slider.clamp(0., 1.) * 100.).round();
    if value < 20. {
        0.
    } else {
        10_f32.powf((value - 100.) / 40.)
    }
}

/// The music slider as amplitude: 0.3 dB a step, silent at 0 (0x10002e90).
pub(crate) fn music_gain(slider: f32) -> f32 {
    let value = slider.clamp(0., 1.) * 100.;
    if value <= 0. {
        0.
    } else {
        10_f32.powf((value - 100.) * 3. / 200.)
    }
}

/// Music and effects amplitudes. Effects go quiet in an unfocused window, as
/// the client's DirectSound buffers do; music plays on.
pub(crate) fn levels(music: f32, sound: f32, focused: bool) -> (f32, f32) {
    let effects = if focused { effects_gain(sound) } else { 0. };
    (music_gain(music), effects)
}

/// The stream is dead and only a new one will sound again.
fn fatal(kind: rodio::CpalErrorKind) -> bool {
    use rodio::CpalErrorKind::{DeviceNotAvailable, StreamInvalidated};
    matches!(kind, DeviceNotAvailable | StreamInvalidated)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Repeat {
    Restart,
    Overlap,
}

struct Voice {
    key: Option<String>,
    player: rodio::Player,
    level: f32,
}

/// NDSound restarts a matching path regardless of actor. Independent
/// kill and drop voices share the limit but never replace each other.
#[derive(Default)]
pub(crate) struct OneShots<const LIMIT: usize> {
    active: Vec<Voice>,
}

impl<const LIMIT: usize> OneShots<LIMIT> {
    pub(crate) fn clear(&mut self) {
        self.active.clear();
    }
    pub(crate) fn prune(&mut self) {
        self.active.retain(|voice| !voice.player.empty());
    }
    pub(crate) fn set_volume(&self, volume: f32) {
        for voice in &self.active {
            voice.player.set_volume(voice.level * volume);
        }
    }
    pub(crate) fn play(
        &mut self,
        mixer: &rodio::mixer::Mixer,
        repeat: Repeat,
        path: &str,
        clip: &SamplesBuffer,
        level: f32,
        volume: f32,
    ) -> bool {
        self.prune();
        let key = (repeat == Repeat::Restart).then(|| path.replace('\\', "/").to_ascii_lowercase());
        if key.is_some()
            && let Some(index) = self.active.iter().position(|v| v.key == key)
        {
            self.active.swap_remove(index).player.stop();
        }
        if self.active.len() >= LIMIT {
            return false;
        }
        let voice = rodio::Player::connect_new(mixer);
        voice.set_volume(level * volume);
        voice.append(clip.clone());
        self.active.push(Voice {
            key,
            player: voice,
            level,
        });
        true
    }
}

pub struct MovementAudio {
    world: world::World,
    windows: Windows,
    interface: HashMap<&'static str, SamplesBuffer>,
    pending_reactions: std::collections::VecDeque<(std::time::Instant, Repeat, u32, Action)>,
    pending_sounds: std::collections::VecDeque<combat::Cue>,
    last_combat: Option<(std::time::Instant, u64)>,
    volume: f32,
    device: Option<MixerDeviceSink>,
    /// The device's mixer, which every effect voice connects to.
    output: Option<rodio::mixer::Mixer>,
    lost: Arc<AtomicBool>,
    retry: Option<Instant>,
    paths: [Option<String>; Action::ALL.len()],
    clips: HashMap<String, SamplesBuffer>,
    item_sounds: HashMap<u32, String>,
    item_clips: HashMap<String, SamplesBuffer>,
    /// Each voice with its level before the effects volume.
    voices: OneShots<64>,
    last_action: Option<(Action, u64)>,
}
#[derive(Clone)]
pub struct Prepared {
    paths: [Option<String>; Action::ALL.len()],
    clips: HashMap<String, SamplesBuffer>,
    item_sounds: HashMap<u32, String>,
    item_clips: HashMap<String, SamplesBuffer>,
}

impl MovementAudio {
    pub fn reset_combat(&mut self) {
        self.pending_reactions.clear();
        self.pending_sounds.clear();
        self.last_combat = None;
        self.voices.clear();
        self.world.clear();
    }
    pub fn mixer(&self) -> Option<&rodio::mixer::Mixer> {
        self.output.as_ref()
    }
    pub fn reconfigure(&mut self, assets: &mut Assets, character: &Character) -> Result<()> {
        self.apply(Prepared::load(assets, character)?);
        Ok(())
    }
    pub fn apply(&mut self, prepared: Prepared) {
        self.paths = prepared.paths;
        self.clips = prepared.clips;
        self.item_sounds = prepared.item_sounds;
        self.item_clips = prepared.item_clips;
        self.last_action = None;
    }
    pub fn load(assets: &mut Assets, character: &Character) -> Result<Self> {
        let prepared = Prepared::load(assets, character)?;
        let interface = Ui::ALL
            .into_iter()
            .map(Ui::path)
            .filter_map(|path| optional_clip(assets, path).map(|clip| (path, clip)))
            .collect();
        Ok(Self {
            world: world::World::load(assets),
            windows: Windows::default(),
            interface,
            pending_reactions: Default::default(),
            pending_sounds: Default::default(),
            last_combat: None,
            volume: 1.0,
            device: None,
            output: None,
            lost: Default::default(),
            retry: None,
            paths: prepared.paths,
            clips: prepared.clips,
            item_sounds: prepared.item_sounds,
            item_clips: prepared.item_clips,
            voices: Default::default(),
            last_action: None,
        })
    }
}
impl Prepared {
    /// Cues shared by every character: drops, impacts, interface, weather,
    /// KO flash and fireworks, each with its decode status.
    #[cfg(feature = "dev-checks")]
    pub fn shared_report(assets: &mut Assets) -> serde_json::Value {
        world::shared_paths(assets)
            .into_iter()
            .map(|path| {
                let clip = assets.read(&path).and_then(decode_audio_bytes);
                serde_json::json!({"path":path,"decoded":clip.is_ok(),"seconds":clip.ok().and_then(|c|c.total_duration()).map(|d|d.as_secs_f32())})
            })
            .collect()
    }
    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({"deviceOpened":false,"cues":Action::ALL.into_iter().filter_map(|action|self.paths[action.index()].as_ref().map(|path|serde_json::json!({"action":action.catalog_id(),"path":path,"decoded":self.clips.contains_key(path),"seconds":self.clips.get(path).and_then(|c|c.total_duration()).map(|d|d.as_secs_f32())}))).collect::<Vec<_>>()})
    }
    pub fn load(assets: &mut Assets, character: &Character) -> Result<Self> {
        let catalog = ActionSoundCatalog::parse(
            &assets.read("ini/sound.ini").unwrap_or_default(),
            &assets.read("ini/ActionSound.ini")?,
        );
        let paths = Action::ALL.map(|action| {
            action_sound(&catalog, character.body_id, character.weapon_action, action)
                .map(str::to_owned)
        });
        let mut clips = HashMap::new();
        for path in paths.iter().flatten() {
            if clips.contains_key(path) {
                continue;
            }
            let decoded = assets.read(path).and_then(decode_audio_bytes);
            match decoded {
                Ok(clip) => {
                    clips.insert(path.clone(), clip);
                }
                Err(error) => eprintln!("Audio: {path}: {error}"),
            }
        }
        let item_sounds = assets
            .read("ini/MediaEffect.ini")
            .map(|bytes| parse_media_effect_sounds(&bytes))
            .unwrap_or_default();
        let mut item_clips = HashMap::new();
        for path in item_sounds.values() {
            if item_clips.contains_key(path) {
                continue;
            }
            match assets.read(path).and_then(decode_audio_bytes) {
                Ok(clip) => {
                    item_clips.insert(path.clone(), clip);
                }
                Err(error) => eprintln!("Audio: {path}: {error}"),
            }
        }
        Ok(Self {
            paths,
            clips,
            item_sounds,
            item_clips,
        })
    }
}
impl MovementAudio {
    pub fn open_device(&mut self) {
        match self.connect() {
            Ok(device) => self.attach(device),
            Err(error) => eprintln!("Audio unavailable: {error}"),
        }
    }
    fn connect(&self) -> std::result::Result<MixerDeviceSink, rodio::DeviceSinkError> {
        let lost = Arc::clone(&self.lost);
        let mut device = DeviceSinkBuilder::from_default_device()?
            .with_error_callback(move |error: rodio::cpal::Error| {
                // Glitches are left unreported; a dead stream is reopened.
                if fatal(error.kind()) {
                    lost.store(true, Ordering::Relaxed);
                }
            })
            .open_sink_or_fallback()?;
        device.log_on_drop(false);
        Ok(device)
    }
    fn attach(&mut self, device: MixerDeviceSink) {
        self.output = Some(device.mixer().clone());
        self.device = Some(device);
        self.retry = None;
    }
    /// Moves to the new default device after the old one goes. This is our own
    /// behaviour: the original client is not known to recover. Returns true
    /// when the output changed, so other players must be rebuilt.
    pub fn recover(&mut self, now: Instant) -> bool {
        let mut changed = false;
        if self.lost.swap(false, Ordering::Relaxed) {
            eprintln!("Audio device lost; reopening the default output");
            self.voices.clear();
            self.world.silence();
            self.output = None;
            self.device = None;
            self.retry = Some(now);
            changed = true;
        }
        if self.retry.is_some_and(|due| now >= due) {
            match self.connect() {
                Ok(device) => {
                    self.attach(device);
                    changed = true;
                }
                // Already reported once; stay quiet until a device appears.
                Err(_) => self.retry = Some(now + RETRY),
            }
        }
        changed
    }

    pub fn update(&mut self, player: &Player) {
        let action = (player.action, player.action_instance);
        if self.last_action == Some(action) {
            return;
        }
        self.last_action = Some(action);
        self.play_action(player.action);
    }
    pub(crate) fn remote_gain(listener: [f32; 2], actor: [f32; 2], master: f32) -> f32 {
        let dx = listener[0] - actor[0];
        let dy = listener[1] - actor[1];
        let dist = (dx * dx + dy * dy).sqrt();
        ((1.0 - dist / 19.0).clamp(0.0, 1.0)) * 0.8 * master.clamp(0.0, 1.0)
    }
    pub fn combat(
        &mut self,
        events: &[(u64, std::time::Instant, sandbox_net::combat::Event)],
        identity: u32,
        listener_tile: [f32; 2],
        actors: &crate::actors::Scene,
    ) {
        self.voices.prune();
        let mut remote_played = 0usize;
        for (sequence, received, event) in events {
            let key = (*received, *sequence);
            if self.last_combat.is_some_and(|last| key <= last) {
                continue;
            }
            self.last_combat = Some(key);
            if let sandbox_net::combat::Event::Spell(p) = event
                && received.elapsed() < std::time::Duration::from_secs(1)
            {
                self.queue_spell((*sequence, *received), p, actors);
            }
            if crate::actors::is_local_level_up(event, identity)
                && received.elapsed() < std::time::Duration::from_secs(1)
            {
                if self.pending_sounds.len() >= combat::CAPACITY {
                    self.pending_sounds.pop_front();
                }
                self.pending_sounds.push_back(combat::Cue {
                    due: *received,
                    repeat: Repeat::Restart,
                    target: None,
                    path: sandbox_net::state::LEVEL_UP_SOUND.to_owned(),
                    missile: None,
                });
            }
            if received.elapsed() < std::time::Duration::from_secs(1) {
                let repeat = combat::repeat(event);
                if let sandbox_net::combat::Event::Interaction(p) = event
                    && p.kind == 14
                {
                    let fall = actors.death_actions(p.target);
                    self.queue_reaction(*received, fall.delay, repeat, p.target, fall.air);
                }
                for (target, delay) in actors.hit_reactions((*sequence, *received), event) {
                    if target != identity || actors.hero_reaction_allowed(*sequence) {
                        self.queue_reaction(*received, delay, repeat, target, Action::Hit);
                    }
                }
                if let Some(impact) = actors.impact((*sequence, *received))
                    && let Some(path) = &impact.sound
                {
                    self.queue_impact(*received, impact.delay, repeat, impact.target, path);
                }
            }
            if received.elapsed() > std::time::Duration::from_secs(1) {
                continue;
            }
            let Some(id) = combat::swing(event, identity, actors) else {
                continue;
            };
            let action = match event {
                sandbox_net::combat::Event::AttackStarted(p)
                | sandbox_net::combat::Event::Interaction(p) => Action::swing(p.swing),
                _ => Action::Attack,
            };
            if id == identity {
                self.play_action(action);
            } else if remote_played < 4
                && let Some(actor) = actors.records.get(&id)
                && let Some(sound) = actors.sound(id)
            {
                let level = Self::remote_gain(listener_tile, actor.position.map(f32::from), 1.);
                if level > 0. && self.play_prepared_gain(Repeat::Restart, sound, action, level) {
                    remote_played += 1;
                }
            }
        }
        self.play_spell_cues(actors, identity, listener_tile);
        self.play_reactions(identity, listener_tile, actors);
    }
    fn queue_reaction(
        &mut self,
        received: std::time::Instant,
        delay: f32,
        repeat: Repeat,
        target: u32,
        action: Action,
    ) {
        if self.pending_reactions.len() >= 64 {
            self.pending_reactions.pop_front();
        }
        let due = received + std::time::Duration::from_secs_f32(delay);
        self.pending_reactions
            .push_back((due, repeat, target, action));
    }
    fn play_reactions(
        &mut self,
        identity: u32,
        listener_tile: [f32; 2],
        actors: &crate::actors::Scene,
    ) {
        let now = std::time::Instant::now();
        let mut waiting = std::collections::VecDeque::new();
        while let Some((due, repeat, target, action)) = self.pending_reactions.pop_front() {
            if now < due {
                waiting.push_back((due, repeat, target, action));
                continue;
            }
            if now.duration_since(due) > std::time::Duration::from_secs(2) {
                continue;
            }
            if target == identity {
                self.play_local_clip(repeat, action);
            } else if let Some(sound) = actors.sound(target) {
                let level = actors.records.get(&target).map_or(0.8, |actor| {
                    Self::remote_gain(listener_tile, actor.position.map(f32::from), 1.)
                });
                if level > 0. {
                    self.play_prepared_gain(repeat, sound, action, level);
                }
            } else {
                waiting.push_back((due, repeat, target, action));
            }
        }
        self.pending_reactions = waiting;
    }
    fn play_action(&mut self, action: Action) {
        self.play_local_clip(Repeat::Restart, action);
    }
    fn play_local_clip(&mut self, repeat: Repeat, action: Action) {
        if let (Some(output), Some(path)) = (&self.output, &self.paths[action.index()])
            && let Some(clip) = self.clips.get(path)
        {
            self.voices
                .play(output, repeat, path, clip, 0.8, self.volume);
        }
    }
    fn play_prepared_gain(
        &mut self,
        repeat: Repeat,
        prepared: &Prepared,
        action: Action,
        level: f32,
    ) -> bool {
        let (Some(output), Some(path)) = (&self.output, &prepared.paths[action.index()]) else {
            return false;
        };
        let Some(clip) = prepared.clips.get(path) else {
            return false;
        };
        self.voices
            .play(output, repeat, path, clip, level, self.volume)
    }

    pub fn update_windows(&mut self, next: Windows) {
        let cues = std::mem::replace(&mut self.windows, next).cues(next);
        for cue in cues {
            self.cue(cue);
        }
    }
    pub fn cue(&mut self, cue: Ui) {
        let path = cue.path();
        if let (Some(output), Some(clip)) = (&self.output, self.interface.get(path)) {
            self.voices
                .play(output, Repeat::Restart, path, clip, 1., self.volume);
        }
    }
    pub fn play_item_use(&mut self, item_kind: u32) {
        if let (Some(output), Some(path)) = (&self.output, self.item_sounds.get(&item_kind))
            && let Some(clip) = self.item_clips.get(path)
        {
            self.voices
                .play(output, Repeat::Restart, path, clip, 0.8, self.volume);
        }
    }
    pub fn check(&self) -> Result<()> {
        for path in self.paths.iter().flatten() {
            if !self.clips.contains_key(path) {
                return Err(format!("Could not decode movement sound {path}").into());
            }
        }
        for path in Ui::ALL.map(Ui::path) {
            if !self.interface.contains_key(path) && !NOT_SHIPPED.contains(&path) {
                return Err(format!("Could not decode interface sound {path}").into());
            }
        }
        self.world.check()?;
        println!("Audio OK: {} decoded movement sounds", self.clips.len());
        Ok(())
    }
    pub fn set_volume(&mut self, volume: f32) {
        let volume = volume.clamp(0.0, 1.0);
        if self.volume == volume {
            return;
        }
        self.volume = volume;
        self.world.set_volume(volume);
        self.voices.set_volume(volume);
    }
}

fn action_sound(
    catalog: &ActionSoundCatalog,
    body_id: u32,
    weapon_id: u32,
    action: Action,
) -> Option<&str> {
    let lookup = |action_id| {
        catalog
            .get(ActionSoundKey {
                body_id,
                weapon_id,
                action_id,
            })
            .or_else(|| {
                catalog.get(ActionSoundKey {
                    body_id,
                    weapon_id: 999,
                    action_id,
                })
            })
    };
    lookup(action.catalog_id()).or_else(|| match action {
        Action::WalkRight => lookup(110),
        _ => None,
    })
}

pub(crate) fn parse_media_effect_sounds(bytes: &[u8]) -> HashMap<u32, String> {
    let catalog = sandbox_data::ini::SectionCatalog::parse(bytes);
    let mut sounds = HashMap::new();
    for section in catalog.sections() {
        let Ok(item_kind) = section.name.trim().parse::<u32>() else {
            continue;
        };
        if let Some(sound) = section
            .first("Sound")
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("none"))
        {
            sounds.insert(item_kind, sound.replace('\\', "/"));
        }
    }
    sounds
}

pub(crate) fn decode_audio_bytes(bytes: Vec<u8>) -> Result<SamplesBuffer> {
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("Audio exceeds 32 MiB safety limit".into());
    }
    let decoder = Decoder::try_from(Cursor::new(bytes))?;
    let channels = decoder.channels();
    let sample_rate = decoder.sample_rate();
    let samples = decoder.collect::<Vec<_>>();
    Ok(SamplesBuffer::new(channels, sample_rate, samples))
}

mod combat;
#[cfg(test)]
#[path = "tests/audio.rs"]
mod tests;
mod ui;
mod world;
pub use ui::{Training, Ui, Windows};
