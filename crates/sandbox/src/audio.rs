// Source: @digitalm1nd on x.com / _dek on Discord - Preservation Conquer project - https://discord.gg/CvKPXEHYRY
use crate::{
    action::Action,
    assets::{Assets, Result},
    character::Character,
    movement::Player,
};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Source, buffer::SamplesBuffer};
use sandbox_data::audio::{ActionSoundCatalog, ActionSoundKey};
use std::{collections::HashMap, io::Cursor};

const OPEN: &str = "sound/DlgOpen.wav";
const CLOSE: &str = "sound/DlgClose.wav";
const CLICK: &str = "sound/BtnClick.wav";

#[derive(Clone, Copy, Default)]
pub struct Windows {
    pub panel: Option<crate::world_ui::Panel>,
    pub overlays: u32,
}
impl Windows {
    fn changes(self, next: Self) -> [bool; 2] {
        let switched = self.panel != next.panel;
        [
            switched && self.panel.is_some() || self.overlays & !next.overlays != 0,
            switched && next.panel.is_some() || next.overlays & !self.overlays != 0,
        ]
    }
}

pub struct MovementAudio {
    windows: Windows,
    interface: HashMap<&'static str, SamplesBuffer>,
    pending_deaths: std::collections::VecDeque<(std::time::Instant, u32)>,
    pending_sounds: std::collections::VecDeque<(std::time::Instant, String)>,
    last_combat: Option<(std::time::Instant, u64)>,
    last_attack: Option<(u32, std::time::Instant)>,
    volume: f32,
    device: Option<MixerDeviceSink>,
    paths: [Option<String>; Action::ALL.len()],
    clips: HashMap<String, SamplesBuffer>,
    item_sounds: HashMap<u32, String>,
    item_clips: HashMap<String, SamplesBuffer>,
    voices: HashMap<String, rodio::Player>,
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
        self.pending_deaths.clear();
        self.pending_sounds.clear();
        self.last_combat = None;
        self.last_attack = None;
        self.voices.clear();
    }
    pub fn mixer(&self) -> Option<&rodio::mixer::Mixer> {
        self.device.as_ref().map(|device| device.mixer())
    }
    pub fn reconfigure(&mut self, assets: &mut Assets, character: &Character) -> Result<()> {
        self.apply(Prepared::load(assets, character)?);
        Ok(())
    }
    pub fn apply(&mut self, prepared: Prepared) {
        self.voices.clear();
        self.paths = prepared.paths;
        self.clips = prepared.clips;
        self.item_sounds = prepared.item_sounds;
        self.item_clips = prepared.item_clips;
        self.last_action = None;
    }
    pub fn load(assets: &mut Assets, character: &Character) -> Result<Self> {
        let prepared = Prepared::load(assets, character)?;
        let interface = [OPEN, CLOSE, CLICK]
            .into_iter()
            .filter_map(|path| {
                assets
                    .read(path)
                    .and_then(decode_audio_bytes)
                    .map_err(|e| eprintln!("Audio: {path}: {e}"))
                    .ok()
                    .map(|clip| (path, clip))
            })
            .collect();
        Ok(Self {
            windows: Windows::default(),
            interface,
            pending_deaths: Default::default(),
            pending_sounds: Default::default(),
            last_combat: None,
            last_attack: None,
            volume: 1.0,
            device: None,
            paths: prepared.paths,
            clips: prepared.clips,
            item_sounds: prepared.item_sounds,
            item_clips: prepared.item_clips,
            voices: HashMap::new(),
            last_action: None,
        })
    }
}
impl Prepared {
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
        match DeviceSinkBuilder::from_default_device()
            .and_then(|builder| builder.open_sink_or_fallback())
        {
            Ok(mut device) => {
                device.log_on_drop(false);
                self.device = Some(device);
            }
            Err(error) => eprintln!("Audio unavailable: {error}"),
        }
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
        self.voices.retain(|_, voice| !voice.empty());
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
                for (path, delay) in actors.sound_cues(p.skill, p.level) {
                    if self.pending_sounds.len() >= 32 {
                        self.pending_sounds.pop_front();
                    }
                    self.pending_sounds
                        .push_back((*received + std::time::Duration::from_secs_f32(delay), path));
                }
            }
            if crate::actors::is_local_level_up(event, identity)
                && received.elapsed() < std::time::Duration::from_secs(1)
            {
                if self.pending_sounds.len() >= 32 {
                    self.pending_sounds.pop_front();
                }
                self.pending_sounds
                    .push_back((*received, sandbox_net::state::LEVEL_UP_SOUND.to_owned()));
            }
            if let sandbox_net::combat::Event::Interaction(p) = event
                && p.kind == 14
                && received.elapsed() < std::time::Duration::from_secs(1)
            {
                if self.pending_deaths.len() >= 32 {
                    self.pending_deaths.pop_front();
                }
                self.pending_deaths
                    .push_back((*received + std::time::Duration::from_millis(200), p.target));
            }
            let sandbox_net::combat::Event::AttackStarted(p) = event else {
                continue;
            };
            if ![2, 14, 25].contains(&p.kind)
                || received.elapsed() > std::time::Duration::from_secs(1)
            {
                continue;
            }
            if p.actor != identity {
                if remote_played < 4
                    && let Some(actor) = actors.records.get(&p.actor)
                    && let Some(sound) = actors.sound(p.actor)
                {
                    let gain = Self::remote_gain(
                        listener_tile,
                        [
                            f32::from(actor.spawn.position[0]),
                            f32::from(actor.spawn.position[1]),
                        ],
                        self.volume,
                    );
                    if gain > 0.01 {
                        self.play_prepared_gain(sound, Action::Attack, gain);
                        remote_played += 1;
                    }
                }
                continue;
            }
            let paired_kill = p.kind == 14
                && self.last_attack.is_some_and(|(target, time)| {
                    target == p.target
                        && received.saturating_duration_since(time)
                            < std::time::Duration::from_secs(1)
                });
            if !paired_kill {
                self.play_action(Action::Attack);
            }
            self.last_attack = Some((p.target, *received));
        }
        let mut waiting = std::collections::VecDeque::new();
        while let Some((due, path)) = self.pending_sounds.pop_front() {
            let now = std::time::Instant::now();
            if now < due {
                waiting.push_back((due, path));
                continue;
            }
            if now.duration_since(due) > std::time::Duration::from_secs(2) {
                continue;
            }
            if let Some(clip) = actors.effect_sounds.get(&path) {
                if let Some(device) = &self.device {
                    let voice = rodio::Player::connect_new(device.mixer());
                    voice.set_volume(0.8 * self.volume);
                    voice.append(clip.clone());
                    self.voices.insert(path, voice);
                }
            } else {
                waiting.push_back((due, path));
            }
        }
        self.pending_sounds = waiting;
        let mut deaths = std::collections::VecDeque::new();
        while let Some((due, target)) = self.pending_deaths.pop_front() {
            let now = std::time::Instant::now();
            if now < due {
                deaths.push_back((due, target));
                continue;
            }
            if now.duration_since(due) > std::time::Duration::from_secs(2) {
                continue;
            }
            if target == identity {
                self.play_action(Action::Dead);
            } else if let Some(sound) = actors.sound(target) {
                let gain = actors
                    .records
                    .get(&target)
                    .map_or(0.8 * self.volume, |actor| {
                        Self::remote_gain(
                            listener_tile,
                            [
                                f32::from(actor.spawn.position[0]),
                                f32::from(actor.spawn.position[1]),
                            ],
                            self.volume,
                        )
                    });
                if gain > 0.01 {
                    self.play_prepared_gain(sound, Action::Dead, gain);
                }
            } else {
                deaths.push_back((due, target));
            }
        }
        self.pending_deaths = deaths;
    }
    fn play_action(&mut self, action: Action) {
        let Some(device) = &self.device else { return };
        let Some(path) = &self.paths[action.index()] else {
            return;
        };
        let Some(clip) = self.clips.get(path) else {
            return;
        };
        if let Some(previous) = self.voices.remove(path) {
            previous.stop();
        }
        let voice = rodio::Player::connect_new(device.mixer());
        voice.set_volume(0.8 * self.volume);
        voice.append(clip.clone());
        self.voices.insert(path.clone(), voice);
    }
    fn play_prepared_gain(&mut self, prepared: &Prepared, action: Action, gain: f32) {
        let Some(path) = &prepared.paths[action.index()] else {
            return;
        };
        let Some(clip) = prepared.clips.get(path) else {
            return;
        };
        let Some(device) = &self.device else { return };
        let voice = rodio::Player::connect_new(device.mixer());
        voice.set_volume(gain.clamp(0.0, 1.0));
        voice.append(clip.clone());
        self.voices.insert(format!("{:?}/{path}", action), voice);
    }

    pub fn update_windows(&mut self, next: Windows) {
        let [closed, opened] = self.windows.changes(next);
        self.windows = next;
        if closed {
            self.interface_sound(CLOSE);
        }
        if opened {
            self.interface_sound(OPEN);
        }
    }
    pub fn button_click(&mut self) {
        self.interface_sound(CLICK);
    }
    fn interface_sound(&mut self, path: &'static str) {
        if let (Some(device), Some(clip)) = (&self.device, self.interface.get(path)) {
            let voice = rodio::Player::connect_new(device.mixer());
            voice.set_volume(self.volume);
            voice.append(clip.clone());
            self.voices.insert(path.into(), voice);
        }
    }
    pub fn play_item_use(&mut self, item_kind: u32) {
        let Some(device) = &self.device else { return };
        let Some(path) = self.item_sounds.get(&item_kind).cloned() else {
            return;
        };
        let Some(clip) = self.item_clips.get(&path) else {
            return;
        };
        if let Some(previous) = self.voices.remove(&path) {
            previous.stop();
        }
        let voice = rodio::Player::connect_new(device.mixer());
        voice.set_volume(0.8 * self.volume);
        voice.append(clip.clone());
        self.voices.insert(path, voice);
    }
    pub fn check(&self) -> Result<()> {
        for path in self.paths.iter().flatten() {
            if !self.clips.contains_key(path) {
                return Err(format!("Could not decode movement sound {path}").into());
            }
        }
        println!("Audio OK: {} decoded movement sounds", self.clips.len());
        Ok(())
    }
    pub fn set_volume(&mut self, volume: f32) {
        let volume = volume.clamp(0.0, 1.0);
        if self.volume == volume {
            return;
        }
        self.volume = volume;
        for (key, voice) in &self.voices {
            voice.set_volume(if self.interface.contains_key(key.as_str()) {
                volume
            } else {
                0.8 * volume
            });
        }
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

#[cfg(test)]
#[path = "tests/audio.rs"]
mod tests;
