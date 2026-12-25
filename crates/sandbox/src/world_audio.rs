//! Authored MusicRegion.ini playlists. Decoding never runs on the redraw thread.
use crate::assets::{Assets, Result};
use rodio::{buffer::SamplesBuffer, mixer::Mixer};
use sandbox_data::ini::SectionCatalog;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
struct Track {
    path: String,
    seconds: u64,
}
#[derive(Debug)]
struct Region {
    #[cfg_attr(not(any(test, feature = "dev-checks")), allow(dead_code))]
    id: u32,
    map: u32,
    bounds: [u32; 4],
    title: Option<Track>,
    tracks: Vec<Track>,
    delay: u64,
}
fn regions(bytes: &[u8]) -> Result<Vec<Region>> {
    if bytes.len() > 1024 * 1024 {
        return Err("Music regions exceed limit".into());
    }
    let ini = SectionCatalog::parse(bytes);
    let mut result = Vec::new();
    for s in ini
        .sections()
        .iter()
        .filter(|s| s.name.starts_with("MusicRegion"))
    {
        let n = |key: &str| -> Result<u32> {
            Ok(s.first(key).ok_or("Missing music-region field")?.parse()?)
        };
        let track = |key: &str, time: &str| -> Result<Option<Track>> {
            let path = s
                .first(key)
                .unwrap_or("NULL")
                .replace('\\', "/")
                .to_ascii_lowercase();
            if path == "null" || path.is_empty() {
                return Ok(None);
            }
            sandbox_data::VirtualPath::try_from(path.as_str())?;
            if !path.starts_with("sound/") || !path.ends_with(".mp3") {
                return Err("Invalid regional music path".into());
            }
            let seconds = s.first(time).unwrap_or("0").parse::<u64>()?;
            if seconds > 3600 {
                return Err("Invalid regional music duration".into());
            }
            Ok(Some(Track { path, seconds }))
        };
        let count = n("Amount")?;
        if count > 32 || result.len() >= 1024 {
            return Err("Excessive music regions/tracks".into());
        }
        let tracks = (0..count)
            .map(|i| track(&format!("Music{i}"), &format!("MusicTime{i}")))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect();
        let delay = u64::from(n("DelayTime")?);
        if delay > 3600 {
            return Err("Invalid music delay".into());
        }
        result.push(Region {
            id: s
                .name
                .strip_prefix("MusicRegion")
                .ok_or("Missing music region ID")?
                .parse()?,
            map: n("Mapid")?,
            bounds: [n("Bound_X")?, n("Bound_Y")?, n("Bound_CX")?, n("Bound_CY")?],
            title: track("TitleMusic", "TitleMusicTime")?,
            tracks,
            delay,
        });
    }
    Ok(result)
}
fn selected(regions: &[Region], map: u32, p: [u32; 2]) -> Option<usize> {
    regions.iter().position(|r| {
        r.map == map
            && p[0] >= r.bounds[0]
            && p[1] >= r.bounds[1]
            && p[0] - r.bounds[0] < r.bounds[2]
            && p[1] - r.bounds[1] < r.bounds[3]
    })
}
type Reply = (u64, std::result::Result<SamplesBuffer, String>);
type Worker = (mpsc::SyncSender<(u64, String)>, mpsc::Receiver<Reply>);
type AmbientWorker = (
    mpsc::SyncSender<String>,
    mpsc::Receiver<(String, std::result::Result<SamplesBuffer, String>)>,
);
pub fn ambient_gain(
    listener_world: [f32; 2],
    sound_world: [f32; 2],
    range: u32,
    volume: u32,
    master: f32,
) -> f32 {
    if range == 0 {
        return 0.0;
    }
    let dx = listener_world[0] - sound_world[0];
    let dy = listener_world[1] - sound_world[1];
    let dist = (dx * dx + dy * dy).sqrt();
    if dist >= range as f32 {
        return 0.0;
    }
    ((1.0 - dist / range as f32).clamp(0.0, 1.0))
        * (volume.min(100) as f32 / 100.0)
        * master.clamp(0.0, 1.0)
}
pub struct WorldAudio {
    root: PathBuf,
    regions: Vec<Region>,
    region: Option<usize>,
    generation: u64,
    index: usize,
    title: bool,
    voice: Option<rodio::Player>,
    deadline: Option<Instant>,
    loading: bool,
    worker: Option<Worker>,
    ambient_map: Option<u32>,
    ambient_sources: Vec<(sandbox_data::map::MapSoundObject, Option<Instant>)>,
    ambient_clips: HashMap<String, SamplesBuffer>,
    ambient_failed: HashSet<String>,
    ambient_pending: HashSet<String>,
    ambient_voices: Vec<rodio::Player>,
    ambient_worker: Option<AmbientWorker>,
}
impl WorldAudio {
    #[cfg(any(test, feature = "dev-checks"))]
    pub fn check(&self, assets: &mut Assets) -> Result<serde_json::Value> {
        use rodio::Source;
        let paths: std::collections::BTreeSet<_> = self
            .regions
            .iter()
            .flat_map(|r| r.title.iter().chain(&r.tracks).map(|t| t.path.clone()))
            .collect();
        let mut tracks = Vec::new();
        for path in paths {
            let clip = crate::audio::decode_audio_bytes(assets.read(&path)?)?;
            let duration = clip
                .total_duration()
                .ok_or("Missing decoded music duration")?
                .as_secs_f64();
            if duration <= 0.0 {
                return Err("Empty regional music clip".into());
            }
            tracks.push(serde_json::json!({"path":path,"decodedSeconds":duration}));
        }
        let probes=[(1002,[430,335]),(1002,[500,500]),(1002,[500,700]),(1002,[200,500]),(1036,[50,50])].map(|(map,position)|serde_json::json!({"map":map,"position":position,"region":selected(&self.regions,map,position).map(|i|self.regions[i].id)}));
        Ok(
            serde_json::json!({"schema":1,"regionCount":self.regions.len(),"tracks":tracks,"selectionProbes":probes,"audioDeviceOpened":false,"audiblePlaybackVerified":false}),
        )
    }
    pub fn load(assets: &mut Assets) -> Result<Self> {
        Ok(Self {
            root: assets.root().to_owned(),
            regions: regions(&assets.read("ini/MusicRegion.ini")?)?,
            region: None,
            generation: 0,
            index: 0,
            title: false,
            voice: None,
            deadline: None,
            loading: false,
            worker: None,
            ambient_map: None,
            ambient_sources: Vec::new(),
            ambient_clips: HashMap::new(),
            ambient_failed: HashSet::new(),
            ambient_pending: HashSet::new(),
            ambient_voices: Vec::new(),
            ambient_worker: None,
        })
    }
    fn stop(&mut self) {
        if let Some(voice) = self.voice.take() {
            voice.stop();
        }
        self.generation = self.generation.wrapping_add(1);
        self.loading = false;
        self.deadline = None;
    }
    /// Drops every player, for a new output device.
    pub fn reset(&mut self) {
        self.stop();
        self.region = None;
        self.ambient_voices.clear();
    }
    pub fn update(
        &mut self,
        map: u32,
        p: [u32; 2],
        mixer: Option<&Mixer>,
        volume: f32,
        active: bool,
    ) {
        let target = if active && mixer.is_some() {
            selected(&self.regions, map, p)
        } else {
            None
        };
        if target != self.region {
            self.stop();
            self.region = target;
            self.index = 0;
            self.title = target.is_some_and(|i| self.regions[i].title.is_some());
        }
        let Some(i) = self.region else {
            return;
        };
        if let Some(voice) = &self.voice {
            voice.set_volume(volume.clamp(0.0, 1.0));
        }
        if let Some((_, rx)) = &self.worker
            && let Ok((generation, clip)) = rx.try_recv()
            && generation == self.generation
        {
            self.loading = false;
            match clip {
                Ok(clip) => {
                    let track = if self.title {
                        self.regions[i].title.as_ref()
                    } else {
                        self.regions[i].tracks.get(self.index)
                    };
                    let seconds = track.map_or(0, |t| t.seconds);
                    if let Some(mixer) = mixer {
                        let voice = rodio::Player::connect_new(mixer);
                        voice.set_volume(volume.clamp(0.0, 1.0));
                        voice.append(clip);
                        self.voice = Some(voice);
                    }
                    self.deadline =
                        (seconds > 0).then(|| Instant::now() + Duration::from_secs(seconds));
                }
                Err(error) => {
                    eprintln!("Regional music unavailable: {error}");
                    self.deadline =
                        Some(Instant::now() + Duration::from_secs(self.regions[i].delay.max(1)));
                    if self.title {
                        self.title = false;
                    } else if !self.regions[i].tracks.is_empty() {
                        self.index = (self.index + 1) % self.regions[i].tracks.len();
                    }
                }
            }
        }
        let now = Instant::now();
        if self.voice.is_some()
            && (self.voice.as_ref().is_some_and(|v| v.empty())
                || self.deadline.is_some_and(|t| now >= t))
        {
            if let Some(v) = self.voice.take() {
                v.stop();
            }
            self.deadline = Some(now + Duration::from_secs(self.regions[i].delay.max(1)));
            if self.title {
                self.title = false;
            } else if !self.regions[i].tracks.is_empty() {
                self.index = (self.index + 1) % self.regions[i].tracks.len();
            }
        }
        if self.loading || self.voice.is_some() || self.deadline.is_some_and(|t| now < t) {
            return;
        }
        self.deadline = None;
        let track = if self.title {
            self.regions[i].title.as_ref()
        } else {
            self.regions[i].tracks.get(self.index)
        };
        let Some(track) = track else {
            return;
        };
        let root = &self.root;
        let (tx, _) = self.worker.get_or_insert_with(|| {
            let root = root.clone();
            let (tx, rx) = mpsc::sync_channel::<(u64, String)>(1);
            let (done, results) = mpsc::sync_channel(1);
            thread::spawn(move || {
                let mut assets = match Assets::open(&root) {
                    Ok(a) => a,
                    Err(_) => return,
                };
                while let Ok((generation, path)) = rx.recv() {
                    let clip = assets
                        .read(&path)
                        .and_then(crate::audio::decode_audio_bytes)
                        .map_err(|e| e.to_string());
                    if done.send((generation, clip)).is_err() {
                        break;
                    }
                }
            });
            (tx, results)
        });
        if tx.try_send((self.generation, track.path.clone())).is_ok() {
            self.loading = true;
        }
    }
    pub fn update_ambient(
        &mut self,
        map: &crate::map::Map,
        listener_tile: [f32; 2],
        mixer: Option<&Mixer>,
        sound_volume: f32,
        active: bool,
    ) {
        if self.ambient_map != Some(map.id) {
            for voice in self.ambient_voices.drain(..) {
                voice.stop();
            }
            self.ambient_map = Some(map.id);
            self.ambient_sources = map
                .data
                .sound_objects
                .iter()
                .take(256)
                .cloned()
                .map(|obj| (obj, None))
                .collect();
        }
        self.ambient_voices.retain(|v| !v.empty());
        if sound_volume <= 0. {
            for voice in self.ambient_voices.drain(..) {
                voice.stop();
            }
        }
        let Some(mixer) = mixer.filter(|_| active && sound_volume > 0.) else {
            return;
        };
        if let Some((_, rx)) = &self.ambient_worker {
            while let Ok((path, result)) = rx.try_recv() {
                self.ambient_pending.remove(&path);
                match result {
                    Ok(clip) if self.ambient_clips.len() < 128 => {
                        self.ambient_clips.insert(path, clip);
                    }
                    Ok(_) => {}
                    Err(_) => {
                        self.ambient_failed.insert(path);
                    }
                }
            }
        }
        let listener_world = [
            (listener_tile[0] - listener_tile[1]) * 32.0 + map.data.width as f32 * 32.0,
            (listener_tile[0] + listener_tile[1]) * 16.0 + 16.0,
        ];
        let now = Instant::now();
        for (obj, next_due) in &mut self.ambient_sources {
            let gain = ambient_gain(
                listener_world,
                [obj.world_x as f32, obj.world_y as f32],
                obj.range,
                obj.volume,
                sound_volume,
            );
            if gain <= 0. {
                continue;
            }
            if next_due.is_some_and(|due| now < due) {
                continue;
            }
            let path = obj.sound_path.as_str();
            if let Some(clip) = self.ambient_clips.get(path) {
                if self.ambient_voices.len() < 16 {
                    let voice = rodio::Player::connect_new(mixer);
                    voice.set_volume(gain);
                    voice.append(clip.clone());
                    self.ambient_voices.push(voice);
                }
                *next_due = Some(now + Duration::from_millis(u64::from(obj.interval_ms.max(500))));
            } else if !self.ambient_failed.contains(path) && !self.ambient_pending.contains(path) {
                let root = &self.root;
                let (tx, _) = self.ambient_worker.get_or_insert_with(|| {
                    let root = root.clone();
                    let (tx, rx) = mpsc::sync_channel::<String>(32);
                    let (done, results) = mpsc::sync_channel(32);
                    thread::spawn(move || {
                        let mut assets = match Assets::open(&root) {
                            Ok(a) => a,
                            Err(_) => return,
                        };
                        while let Ok(path) = rx.recv() {
                            let clip = assets
                                .read(&path)
                                .and_then(crate::audio::decode_audio_bytes)
                                .map_err(|e| e.to_string());
                            if done.send((path, clip)).is_err() {
                                break;
                            }
                        }
                    });
                    (tx, results)
                });
                if tx.try_send(path.to_owned()).is_ok() {
                    self.ambient_pending.insert(path.to_owned());
                }
            }
        }
    }
}
#[cfg(test)]
#[path = "tests/world_audio.rs"]
mod tests;
