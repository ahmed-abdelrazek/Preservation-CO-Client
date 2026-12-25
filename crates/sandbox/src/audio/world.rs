//! Cues that do not belong to any character model: floor-item drops, the XP
//! kill milestone, gem enchants, fireworks and weather loops.
//! Native evidence: docs/actors-combat.md.
use super::MovementAudio;
use crate::assets::Assets;
use rodio::{Source, buffer::SamplesBuffer};
use sandbox_data::{drop_sound, weather_sound};
use sandbox_net::{packet::Weather, state::ServiceCue};
use std::{collections::HashMap, time::Instant};

/// Conquer.exe 5065 `0x4dc541..0x4dc567`.
pub(super) const KO_FLASH: &str = "sound/KOflash.wav";
const FIREWORK: &str = "sound/firework1.wav";

/// Native volume to amplitude: NDSound attenuates 0.5 dB per step below 100
/// and clamps anything louder to full.
fn native_gain(volume: u32) -> f32 {
    10_f32.powf((volume.min(100) as f32 - 100.) / 40.)
}

#[derive(Default)]
pub(super) struct World {
    pub clips: HashMap<&'static str, SamplesBuffer>,
    /// One-shots, each with its level before the effects volume.
    voices: Vec<(rodio::Player, f32)>,
    last_drop: Option<(Instant, u64)>,
    ko_count: u32,
    last_cue: Option<(Instant, u64)>,
    weather: Option<(&'static str, rodio::Player, f32)>,
}

/// The cues `World` plays.
fn own_paths() -> impl Iterator<Item = &'static str> {
    drop_sound::ALL
        .into_iter()
        .chain(weather_sound::ALL)
        .chain([KO_FLASH, FIREWORK])
}

/// Every character-independent cue, including interface and weapon impacts.
#[cfg(feature = "dev-checks")]
pub(super) fn shared_paths(assets: &mut Assets) -> std::collections::BTreeSet<String> {
    let mut paths: std::collections::BTreeSet<String> = own_paths()
        .chain(super::Ui::ALL.map(super::Ui::path))
        .map(str::to_owned)
        .collect();
    let catalog = sandbox_data::weapon_effect::Catalog::parse(
        &assets.read("ini/WeaponEffect.ini").unwrap_or_default(),
    );
    for record in catalog.records() {
        paths.extend(
            [&record.hit.sound, &record.blocked.sound]
                .into_iter()
                .flatten()
                .cloned(),
        );
    }
    paths
}

impl World {
    pub fn load(assets: &mut Assets) -> Self {
        let clips = own_paths()
            .filter_map(|path| super::optional_clip(assets, path).map(|clip| (path, clip)))
            .collect();
        Self {
            clips,
            ..Default::default()
        }
    }
    pub fn clear(&mut self) {
        self.silence();
        self.ko_count = 0;
    }
    /// Stops every player, keeping what has already been heard.
    pub fn silence(&mut self) {
        self.voices.clear();
        self.weather = None;
    }
    /// Server replies not yet heard. Returns whether an enchant should flash
    /// now; fireworks are timed by `crate::fireworks`.
    pub fn fresh_cues(&mut self, cues: &[(u64, Instant, ServiceCue)]) -> bool {
        let mut enchanted = false;
        for &(sequence, received, cue) in cues {
            let key = (received, sequence);
            if self.last_cue.is_some_and(|last| key <= last) {
                continue;
            }
            self.last_cue = Some(key);
            enchanted |= cue == ServiceCue::Enchanted && received.elapsed().as_secs() < 1;
        }
        enchanted
    }
    /// Keeps one loop matching the server's weather, restarting only when the
    /// clip changes.
    pub fn set_weather(
        &mut self,
        mixer: Option<&rodio::mixer::Mixer>,
        weather: Option<Weather>,
        master: f32,
    ) {
        let wanted = weather.and_then(|w| {
            weather_sound::looping(w.weather_type, w.intensity, w.direction, w.appearance)
        });
        let Some((path, level)) = wanted else {
            self.weather = None;
            return;
        };
        let level = 0.8 * native_gain(level);
        let gain = level * master;
        if let Some((playing, voice, stored)) = &mut self.weather
            && *playing == path
        {
            *stored = level;
            voice.set_volume(gain);
            return;
        }
        // Dropping the old player stops it.
        self.weather = None;
        let (Some(mixer), Some(clip)) = (mixer, self.clips.get(path)) else {
            return;
        };
        let voice = rodio::Player::connect_new(mixer);
        voice.set_volume(gain);
        voice.append(clip.clone().repeat_infinite());
        self.weather = Some((path, voice, level));
    }
    /// Every clip this module plays must have decoded.
    pub fn check(&self) -> crate::assets::Result<()> {
        for path in own_paths() {
            if !self.clips.contains_key(path) && !super::NOT_SHIPPED.contains(&path) {
                return Err(format!("Could not decode world sound {path}").into());
            }
        }
        Ok(())
    }
    #[cfg(test)]
    pub fn volumes(&self) -> impl Iterator<Item = f32> {
        self.voices
            .iter()
            .map(|(voice, _)| voice)
            .chain(self.weather.iter().map(|(_, voice, _)| voice))
            .map(rodio::Player::volume)
    }
    pub fn set_volume(&self, volume: f32) {
        for (voice, level) in &self.voices {
            voice.set_volume(level * volume);
        }
        if let Some((_, voice, level)) = &self.weather {
            voice.set_volume(level * volume);
        }
    }
    /// Drops not yet heard and still fresh. Each sequence is returned once.
    pub fn fresh_drops(
        &mut self,
        drops: &[(u64, Instant, sandbox_net::ground::Item)],
    ) -> Vec<sandbox_net::ground::Item> {
        let mut fresh = Vec::new();
        for (sequence, received, item) in drops {
            let key = (*received, *sequence);
            if self.last_drop.is_some_and(|last| key <= last) {
                continue;
            }
            self.last_drop = Some(key);
            if received.elapsed().as_secs() < 1 {
                fresh.push(item.clone());
            }
        }
        fresh
    }
    /// True when the displayed XP kill count becomes exactly 20, 50 or a
    /// multiple of 100 (native compares the value, not a crossing).
    pub fn ko_milestone(&mut self, count: u32) -> bool {
        let previous = std::mem::replace(&mut self.ko_count, count);
        count != previous && count > 0 && (count == 20 || count == 50 || count.is_multiple_of(100))
    }
}

impl MovementAudio {
    pub fn drops(
        &mut self,
        drops: &[(u64, Instant, sandbox_net::ground::Item)],
        listener: [f32; 2],
    ) {
        for item in self.world.fresh_drops(drops).into_iter().take(4) {
            let tile = [f32::from(item.x), f32::from(item.y)];
            let level = Self::remote_gain(listener, tile, 1.);
            if level > 0. {
                self.play_world(drop_sound::clip(item.kind), level);
            }
        }
    }
    pub fn service_cues(&mut self, cues: &[(u64, Instant, ServiceCue)]) {
        if self.world.fresh_cues(cues) {
            self.play_world(KO_FLASH, 0.8);
        }
    }
    /// Per-frame: one report for each firework burst that just began, and the
    /// loop for the current weather.
    pub fn world_tick(&mut self, weather: Option<Weather>, bursts: usize) {
        for _ in 0..bursts {
            self.play_world(FIREWORK, 0.8);
        }
        self.world
            .set_weather(self.output.as_ref(), weather, self.volume);
    }
    pub fn ko_count(&mut self, count: u32) {
        if self.world.ko_milestone(count) {
            self.play_world(KO_FLASH, 0.8);
        }
    }
    fn play_world(&mut self, path: &str, level: f32) {
        let Some(output) = &self.output else { return };
        let Some(clip) = self.world.clips.get(path) else {
            return;
        };
        self.world.voices.retain(|(voice, _)| !voice.empty());
        if self.world.voices.len() >= 16 {
            self.world.voices.remove(0).0.stop();
        }
        let voice = rodio::Player::connect_new(output);
        voice.set_volume((level * self.volume).clamp(0.0, 1.0));
        voice.append(clip.clone());
        self.world.voices.push((voice, level));
    }
}

#[cfg(test)]
#[path = "../tests/audio_world.rs"]
mod tests;
