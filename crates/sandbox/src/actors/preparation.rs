use super::*;
impl Scene {
    pub fn replace(&mut self, actors: Vec<Actor>) {
        let identities: HashSet<_> = actors.iter().map(|a| a.spawn.identity).collect();
        for (id, actor) in &self.records {
            if !identities.contains(id)
                && let Some(sound) = self.sounds.get(&key(actor))
            {
                self.recent_sounds
                    .insert(*id, (Instant::now(), sound.clone()));
            }
        }
        self.recent_sounds
            .retain(|id, (time, _)| !identities.contains(id) && time.elapsed().as_secs() < 3);
        while self.recent_sounds.len() > 64 {
            if let Some(id) = self
                .recent_sounds
                .iter()
                .min_by_key(|(_, v)| v.0)
                .map(|(id, _)| *id)
            {
                self.recent_sounds.remove(&id);
            }
        }
        let keys: BTreeMap<_, _> = actors.iter().map(|a| (a.spawn.identity, key(a))).collect();
        self.loading_bodies.retain(|id, _| identities.contains(id));
        for actor in &actors {
            let id = actor.spawn.identity;
            let Some(previous) = self.records.get(&id).filter(|old| {
                id >= 1_000_000
                    && old.visible_since == actor.visible_since
                    && old.spawn.lookface == actor.spawn.lookface
                    && old.spawn.hair == actor.spawn.hair
                    && !old.is_ghost()
                    && !actor.is_ghost()
                    && sandbox_net::actors::transform_id(actor.spawn.lookface) == 0
                    && actor.spawn.equipment != [0; 5]
            }) else {
                self.loading_bodies.remove(&id);
                continue;
            };
            if previous.spawn.equipment == [0; 5]
                && let Some(body) = self.appearance_keys.get(&id)
                && self.models.contains_key(body)
            {
                self.loading_bodies.insert(id, body.clone());
            }
        }
        if self.appearance_keys != keys {
            self.appearances_ready = false;
            self.appearance_keys = keys;
        }
        // Never carry a previous occupant's fall or last damage into a reused ID.
        self.last_damage.retain(|id, _| identities.contains(id));
        let now = Instant::now();
        self.remote_lifts.retain(|id, _| identities.contains(id));
        for actor in &actors {
            let id = actor.spawn.identity;
            let previous_flags = self
                .records
                .get(&id)
                .filter(|old| old.visible_since == actor.visible_since)
                .map(|old| old.spawn.flags);
            let previous = self
                .remote_lifts
                .remove(&id)
                .filter(|_| previous_flags.is_some());
            // A kind 14 interaction can arrive before the dead status.
            let flags = actor.spawn.flags
                | if actor.motion == Motion::Dead {
                    0x20
                } else {
                    0
                };
            if let Some(lift) = Lift::sync(previous, previous_flags, flags, now) {
                self.remote_lifts.insert(id, lift);
            }
        }
        self.records = actors.into_iter().map(|a| (a.spawn.identity, a)).collect();
        self.deaths.retain(|id, _| {
            *id == self.local_identity
                || self
                    .records
                    .get(id)
                    .is_some_and(|a| a.motion == Motion::Dead)
        });
    }
    pub fn model(&self, actor: &Actor) -> Option<&Character> {
        if let Some(ghost) = self.ghosts.remote(actor) {
            return Some(&ghost.character);
        }
        self.models
            .get(self.appearance_keys.get(&actor.spawn.identity)?)
    }
    // Rendering only. Sounds, effects and combat queries need the exact model.
    pub(crate) fn draw_model(&self, actor: &Actor) -> Option<&Character> {
        self.model(actor).or_else(|| {
            let id = actor.spawn.identity;
            let body = self.loading_bodies.get(&id)?;
            if self.appearances_ready || self.failed.contains(self.appearance_keys.get(&id)?) {
                return None;
            }
            self.models.get(body)
        })
    }
    pub fn sound(&self, identity: u32) -> Option<&crate::audio::Prepared> {
        if let Some(ghost) = self
            .records
            .get(&identity)
            .and_then(|a| self.ghosts.remote(a))
        {
            return Some(&ghost.audio);
        }
        self.appearance_keys
            .get(&identity)
            .and_then(|k| self.sounds.get(k))
            .or_else(|| {
                self.recent_sounds
                    .get(&identity)
                    .filter(|(time, _)| time.elapsed().as_secs() < 3)
                    .map(|(_, sound)| sound)
            })
    }
    fn retain_appearances(&mut self, limit: usize) {
        let visible: HashSet<_> = self.appearance_keys.values().collect();
        // Ghosts use shared models. Keep an already loaded human body for
        // immediate revival, without taking slots needed by visible actors.
        let mut returning: HashSet<_> = self
            .records
            .values()
            .filter(|a| a.spawn.human() && a.is_ghost())
            .map(|a| appearance_key(&a.spawn, a.spawn.lookface % 10_000_000, false))
            .filter(|k| self.models.contains_key(k) && !visible.contains(k))
            .take(limit.saturating_sub(visible.len()))
            .collect();
        for body in self.loading_bodies.values() {
            if visible.len() + returning.len() >= limit {
                break;
            }
            if !visible.contains(body) && self.models.contains_key(body) {
                returning.insert(body.clone());
            }
        }
        self.models
            .retain(|k, _| visible.contains(k) || returning.contains(k));
        self.sounds
            .retain(|k, _| visible.contains(k) || returning.contains(k));
        self.failed.retain(|k| visible.contains(k));
        self.loading_bodies
            .retain(|_, k| self.models.contains_key(k));
    }
    pub fn poll(&mut self, root: &Path) {
        self.poll_effects(root);
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            match self.job.take().expect("finished actor job").join() {
                Ok(models) => {
                    for (k, result) in models {
                        match result {
                            Ok((model, sound)) => {
                                self.sounds.insert(k.clone(), sound);
                                self.models.insert(k, model);
                            }
                            Err(error) => {
                                eprintln!("Actor appearance unavailable ({k}): {error}");
                                self.failed.insert(k);
                            }
                        }
                    }
                }
                Err(_) => {
                    self.failed.extend(self.records.values().map(key));
                }
            }
        }
        if self.job.is_some() || self.appearances_ready {
            return;
        }
        const MODEL_LIMIT: usize = 64;
        self.retain_appearances(MODEL_LIMIT);
        let capacity = MODEL_LIMIT.saturating_sub(self.models.len());
        let mut seen = HashSet::new();
        let missing: Vec<_> = self
            .appearance_keys
            .iter()
            .filter_map(|(id, k)| {
                if self.models.contains_key(k) || self.failed.contains(k) || !seen.insert(k) {
                    return None;
                }
                let actor = self.records.get(id)?;
                if self.ghosts.remote(actor).is_some() {
                    return None;
                }
                Some((k.clone(), actor.spawn.clone()))
            })
            .take(capacity.min(4))
            .collect();
        if missing.is_empty() {
            self.appearances_ready = true;
            return;
        }
        let root = root.to_owned();
        self.job = Some(std::thread::spawn(move || {
            let mut assets = match Assets::open(&root) {
                Ok(a) => a,
                Err(e) => {
                    return missing
                        .into_iter()
                        .map(|(k, _)| (k, Err(e.to_string())))
                        .collect();
                }
            };
            missing
                .into_iter()
                .map(|(k, s)| {
                    (
                        k,
                        Character::load_actor(&mut assets, &s)
                            .and_then(|model| {
                                let sound = crate::audio::Prepared::load(&mut assets, &model)?;
                                Ok((model, sound))
                            })
                            .map_err(|e| e.to_string()),
                    )
                })
                .collect()
        }));
    }
    pub(super) fn poll_effects(&mut self, root: &Path) {
        if self.effect_job.as_ref().is_some_and(|j| j.is_finished()) {
            match self.effect_job.take().expect("finished effect job").join() {
                Ok((results, sounds, terrain)) => {
                    for (name, result) in terrain {
                        match result {
                            Ok(sequence) => {
                                self.terrain.insert(name, sequence);
                            }
                            Err(error) => {
                                eprintln!("Terrain magic {name}: {error}");
                                self.failed_terrain.insert(name);
                            }
                        }
                    }
                    for (name, result) in sounds {
                        match result {
                            Ok(clip) => {
                                self.effect_sounds.insert(name, clip);
                            }
                            Err(error) => {
                                eprintln!("Combat sound {name}: {error}");
                                self.failed_sounds.insert(name);
                            }
                        }
                    }
                    for (name, result) in results {
                        match result {
                            Ok(effect) => {
                                self.effects.insert(name, effect);
                            }
                            Err(error) => {
                                eprintln!("Server effect {name} unavailable: {error}");
                                self.failed_effects.insert(name);
                            }
                        }
                    }
                }
                Err(_) => return,
            }
        }
        if self.effect_job.is_some() {
            return;
        }
        let mut names: HashSet<String> = self
            .visuals()
            .into_iter()
            .map(|v| v.name)
            .take(64)
            .collect();
        if self.local_flags & 0x20 != 0 && names.len() < 64 {
            names.insert("bless".into());
        }
        names.extend(self.noble_assets());
        names.extend(self.extra_effects.iter().take(32).cloned());
        if (!self.souls.is_empty() || !self.records.is_empty()) && names.len() + 2 <= 64 {
            names.insert(SOUL_EFFECT.into());
            names.insert(SOUL_ARRIVAL_EFFECT.into());
        }
        let impacts: std::collections::BTreeSet<&str> = self
            .impact_assets()
            .filter_map(|pair| pair.effect.as_deref())
            .collect();
        for name in impacts {
            if names.len() < 64 {
                names.insert(name.to_owned());
            }
        }
        let profiles = self.learned.iter().map(|s| (s.identity, s.level)).chain(
            self.events.iter().filter_map(|(_, _, e)| {
                if let sandbox_net::combat::Event::Spell(p) = e {
                    Some((p.skill, p.level))
                } else {
                    None
                }
            }),
        );
        let terrain_names: HashSet<_> = profiles
            .filter_map(|(id, level)| {
                self.magic
                    .as_ref()?
                    .records
                    .get(&(u32::from(id), u32::from(level)))
            })
            .filter(|d| d.playback() == 3)
            .filter_map(|d| d.asset(1444))
            .take(64)
            .collect();
        self.terrain.retain(|name, _| terrain_names.contains(name));
        self.failed_terrain
            .retain(|name| terrain_names.contains(name));
        for sequence in self.terrain.values() {
            for row in &sequence.entries {
                if names.len() < 64 {
                    names.insert(row.effect.clone());
                }
            }
        }
        let missing_terrain: Vec<_> = terrain_names
            .into_iter()
            .filter(|name| !self.terrain.contains_key(name) && !self.failed_terrain.contains(name))
            .take(4)
            .collect();
        for skill in &self.learned {
            if let Some(d) = self.magic.as_ref().and_then(|c| {
                c.records
                    .get(&(u32::from(skill.identity), u32::from(skill.level)))
            }) {
                for offset in [792, 1120] {
                    if names.len() < 64
                        && let Some(name) = d.asset(offset)
                    {
                        names.insert(name);
                    }
                }
            }
        }
        let mut sounds: HashSet<_> = self
            .events
            .iter()
            .filter(|(_, time, _)| time.elapsed().as_secs() < 60)
            .filter_map(|(_, _, e)| {
                if let sandbox_net::combat::Event::Spell(p) = e {
                    Some(self.sound_cues(p.skill, p.level))
                } else {
                    None
                }
            })
            .flatten()
            .map(|(name, _)| name)
            .take(64)
            .collect();
        for skill in &self.learned {
            for (name, _) in self.sound_cues(skill.identity, skill.level) {
                if sounds.len() < 64 {
                    sounds.insert(name);
                }
            }
        }
        if self.events.iter().any(|(_, time, event)| {
            time.elapsed().as_secs() < 60 && is_local_level_up(event, self.local_identity)
        }) {
            sounds.insert(sandbox_net::state::LEVEL_UP_SOUND.to_owned());
        }
        sounds.extend(self.impact_assets().filter_map(|pair| pair.sound.clone()));
        self.effect_sounds.retain(|name, _| sounds.contains(name));
        self.failed_sounds.retain(|name| sounds.contains(name));
        let missing_audio: Vec<_> = sounds
            .into_iter()
            .filter(|name| {
                !self.effect_sounds.contains_key(name) && !self.failed_sounds.contains(name)
            })
            .take(4)
            .collect();
        self.effects.retain(|name, _| names.contains(name));
        self.failed_effects.retain(|name| names.contains(name));
        let missing: Vec<_> = names
            .into_iter()
            .filter(|name| !self.effects.contains_key(name) && !self.failed_effects.contains(name))
            .take(4)
            .collect();
        if missing.is_empty() && missing_audio.is_empty() && missing_terrain.is_empty() {
            return;
        }
        let root = root.to_owned();
        self.effect_job = Some(std::thread::spawn(move || {
            let prepare = || -> crate::assets::Result<_> {
                let mut assets = Assets::open(&root)?;
                let catalog = crate::weapon_effects::Catalog::load(&mut assets)?;
                let textures =
                    sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
                Ok((assets, catalog, textures))
            };
            let (mut assets, catalog, textures) = match prepare() {
                Ok(v) => v,
                Err(e) => {
                    return (
                        missing
                            .into_iter()
                            .map(|name| (name, Err(e.to_string())))
                            .collect(),
                        missing_audio
                            .into_iter()
                            .map(|name| (name, Err(e.to_string())))
                            .collect(),
                        missing_terrain
                            .into_iter()
                            .map(|name| (name, Err(e.to_string())))
                            .collect(),
                    );
                }
            };
            let models = missing
                .into_iter()
                .map(|name| {
                    let result = crate::character::CoolEffect::load(
                        &mut assets,
                        &catalog,
                        &textures,
                        name.clone(),
                    )
                    .map_err(|e| e.to_string());
                    (name, result)
                })
                .collect();
            let sounds = missing_audio
                .into_iter()
                .map(|name| {
                    let result = assets
                        .read(&name)
                        .and_then(crate::audio::decode_audio_bytes)
                        .map_err(|e| e.to_string());
                    (name, result)
                })
                .collect();
            let terrain = missing_terrain
                .into_iter()
                .map(|name| {
                    let result = assets
                        .read(&format!("ini/tme/{name}"))
                        .and_then(|b| sandbox_data::terrain_magic::Sequence::parse(&b))
                        .map_err(|e| e.to_string());
                    (name, result)
                })
                .collect();
            (models, sounds, terrain)
        }));
    }
}
#[test]
fn remote_revival_reuses_only_matching_human_models_with_spare_capacity() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("data.wdf").is_file() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let model = Character::load_preview(&mut assets, 3, 100).unwrap();
    let mut scene = Scene::default();
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&1_000_001u32.to_le_bytes());
    raw[8..12].copy_from_slice(&11003u32.to_le_bytes());
    let human = Actor::new(
        sandbox_net::actors::Spawn::decode(&raw).unwrap(),
        Instant::now(),
    );
    scene.models.insert(key(&human), model);
    let mut ghost = human.clone();
    for (look, flags) in [(11003, 0x420), (980011003, 0x420), (980011003, 0)] {
        ghost.spawn.lookface = look;
        ghost.spawn.flags = flags;
        scene.replace(vec![ghost.clone()]);
        scene.retain_appearances(64);
        assert!(scene.model(&ghost).is_none());
    }
    scene.replace(vec![human.clone()]);
    assert!(scene.model(&human).is_some());
    scene.replace(vec![ghost]);
    scene.retain_appearances(1);
    assert!(scene.models.is_empty());
}

#[test]
fn equipment_loading_only_reuses_an_unarmed_body_until_view_exit_or_eviction() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("data.wdf").is_file() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&1_000_001u32.to_le_bytes());
    raw[8..12].copy_from_slice(&11003u32.to_le_bytes());
    let human = Actor::new(
        sandbox_net::actors::Spawn::decode(&raw).unwrap(),
        Instant::now(),
    );
    let mut scene = Scene::default();
    scene.replace(vec![human.clone()]);
    let model = Character::load_preview(&mut assets, 3, 100).unwrap();
    scene.models.insert(key(&human), model);
    let mut changed = human.clone();
    changed.spawn.equipment[3] = 420239;
    scene.replace(vec![changed.clone()]);
    scene.retain_appearances(2);
    assert!(scene.draw_model(&changed).is_some());
    assert!(scene.model(&changed).is_none());
    changed.spawn.equipment[3] = 410003;
    scene.replace(vec![changed.clone()]);
    assert!(scene.draw_model(&changed).is_some());
    changed.visible_since += std::time::Duration::from_secs(1);
    scene.replace(vec![changed.clone()]);
    assert!(scene.draw_model(&changed).is_none());
    scene.replace(vec![]);
    let mut next = human;
    next.visible_since = changed.visible_since;
    scene.replace(vec![next]);
    scene.replace(vec![changed.clone()]);
    assert!(scene.draw_model(&changed).is_some());
    scene.retain_appearances(1);
    assert!(scene.models.is_empty());
    assert!(scene.draw_model(&changed).is_none());
}

#[test]
fn transfer_detaches_pending_gear_and_handles_missing_assets_on_return() {
    use std::sync::mpsc;
    use std::time::Duration;

    let mut map = crate::npc::Scene::default();
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&4_983_956u32.to_le_bytes());
    raw[8..12].copy_from_slice(&11003u32.to_le_bytes());
    let mut player = Actor::new(
        sandbox_net::actors::Spawn::decode(&raw).unwrap(),
        Instant::now(),
    );
    let id = player.spawn.identity;
    player.spawn.equipment[3] = 420009;
    map.actors.replace(vec![player.clone()]);
    let sword = key(&player);
    let (release, held) = mpsc::channel();
    let (done, finished) = mpsc::channel();
    let timeout = Duration::from_secs(5);
    map.actors.job = Some(std::thread::spawn(move || {
        held.recv_timeout(timeout).unwrap();
        let result = vec![(sword, Err("old map".into()))];
        done.send(()).unwrap();
        result
    }));

    map.reset_for_map_transfer();
    assert!(map.actors.job.is_none());
    assert!(map.actors.records.is_empty());
    assert!(map.actors.appearance_keys.is_empty());
    assert!(map.actors.sound(id).is_none());
    release.send(()).unwrap();
    finished.recv_timeout(timeout).unwrap();

    map.reset_for_map_transfer();
    player.spawn.equipment = [0, 0, 131009, 0, 0];
    let scene = &mut map.actors;
    scene.replace(vec![player.clone()]);
    // A file cannot be an asset directory, even on a fully provisioned machine.
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    scene.poll(&missing);
    let start = Instant::now();
    while !scene.job.as_ref().unwrap().is_finished() {
        assert!(start.elapsed() < timeout);
        std::thread::yield_now();
    }
    scene.poll(&missing);
    assert_eq!(scene.failed, HashSet::from([key(&player)]));
    assert!(scene.appearances_ready && scene.job.is_none());
    assert_eq!(scene.records[&id].spawn.equipment, player.spawn.equipment);
    assert!(scene.draw_model(&player).is_none());
    assert!(scene.sound(id).is_none());
    scene.replace(vec![]);
    scene.poll(&missing);
    assert!(scene.failed.is_empty());
}

#[test]
fn appearance_refresh_depends_on_look_and_equipment_not_motion() {
    let mut scene = Scene::default();
    let mut raw = vec![0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&1_000_001u32.to_le_bytes());
    raw[8..12].copy_from_slice(&1003u32.to_le_bytes());
    let mut actor = Actor::new(
        sandbox_net::actors::Spawn::decode(&raw).unwrap(),
        Instant::now(),
    );
    scene.replace(vec![actor.clone()]);
    scene.appearances_ready = true;
    actor.position = [77, 44];
    scene.replace(vec![actor.clone()]);
    assert!(scene.appearances_ready);
    actor.spawn.lookface += 2_070_000_000;
    scene.replace(vec![actor.clone()]);
    assert!(!scene.appearances_ready);
    scene.appearances_ready = true;
    actor.spawn.equipment[3] = 420239;
    scene.replace(vec![actor]);
    assert!(!scene.appearances_ready);
    scene.replace(vec![]);
    assert!(scene.appearance_keys.is_empty());
}
