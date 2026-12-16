use super::*;
fn insignia(rank: u32, look: u32) -> Option<&'static str> {
    Some(match rank {
        1 => "InsigniaNoble02s",
        3 => "InsigniaNoble03s",
        5 => "InsigniaNoble04s",
        7 => "InsigniaNoble05s",
        9 => "InsigniaNoble06s",
        12 if matches!(look % 10000, 2001 | 2002) => "SynQueens",
        12 => "SynKings",
        _ => return None,
    })
}
// Conquer 0x4c98e3 marks each remote actor after its first presentation.
// 0x4b8028 uses the same assets for local promotions.
fn arrival(key: &str) -> &'static [&'static str] {
    match key {
        "SynKings" => &["letter7", "coronet4"],
        "SynQueens" => &["letter6", "coronet3"],
        "InsigniaNoble02s" => &["letter2", "coronet6"],
        "InsigniaNoble03s" => &["letter3", "coronet7"],
        "InsigniaNoble04s" => &["letter1"],
        "InsigniaNoble05s" => &["letter5"],
        "InsigniaNoble06s" => &["letter4"],
        _ => &[],
    }
}
fn title_finished(elapsed: f32, timing: Option<(f32, f32)>) -> bool {
    timing.is_some_and(|(delay, duration)| elapsed >= delay + duration)
}
impl Scene {
    pub(super) fn noble_visuals(&self, out: &mut Vec<Visual>) {
        for (&id, &(key, _)) in &self.noble_effects {
            let Some(&start) = self.noble_started.get(&id) else {
                continue;
            };
            let elapsed = start.elapsed().as_secs_f32();
            // A paired floor effect must not outlive its title.
            let layers = arrival(key);
            let title = layers
                .first()
                .and_then(|k| self.effects.get(*k))
                .map(|e| (e.delay, e.duration));
            if title_finished(elapsed, title) {
                continue;
            }
            for &name in layers {
                if self
                    .effects
                    .get(name)
                    .is_some_and(|e| elapsed < e.delay + e.duration)
                {
                    let mut v = Visual::role(id, start, name.into(), 0., false);
                    v.scale = NOBLE_SCALE;
                    v.offset = match name {
                        "letter7" => [0., -145.],
                        "letter6" => [0., -167.],
                        "letter4" | "letter5" => [0., -170.],
                        "letter1" => [10., -10.],
                        "letter2" | "letter3" => [5., 5.],
                        _ => [0., 0.],
                    };
                    out.push(v);
                }
            }
        }
    }
    pub(super) fn noble_assets(&self) -> impl Iterator<Item = String> + '_ {
        self.noble_effects
            .values()
            .flat_map(|(key, _)| arrival(key).iter().copied().chain(std::iter::once(*key)))
            .map(str::to_owned)
    }
    pub fn sync_nobility(&mut self, status: Option<&sandbox_net::state::Snapshot>) {
        if let Some(s) = status {
            if self.guild_names != s.social.guild_names {
                self.guild_names.clone_from(&s.social.guild_names);
            }
        } else {
            self.guild_names.clear();
        }
        self.hero_lookface = status.map_or(0, |s| s.character.lookface);
        let hero = status.and_then(|s| {
            Some((
                s.character.identity,
                s.nobility.as_ref()?.bonus,
                s.character.lookface,
            ))
        });
        let records = &self.records;
        self.noble_effects
            .retain(|id, _| records.contains_key(id) || hero.is_some_and(|h| h.0 == *id));
        self.noble_started
            .retain(|id, _| self.noble_effects.contains_key(id));
        for (id, rank, look) in hero.into_iter().chain(
            records
                .values()
                .map(|a| (a.spawn.identity, a.nobility, a.spawn.lookface)),
        ) {
            if let Some(name) = insignia(rank, look) {
                if self.noble_effects.get(&id).is_none_or(|v| v.0 != name) {
                    self.noble_effects.insert(id, (name, Instant::now()));
                    self.noble_started.remove(&id);
                }
                if !self.noble_started.contains_key(&id)
                    && arrival(name)
                        .iter()
                        .all(|&k| self.effects.contains_key(k) || self.failed_effects.contains(k))
                    && (id == self.local_identity
                        || records
                            .get(&id)
                            .is_some_and(|actor| self.model(actor).is_some()))
                {
                    self.noble_started.insert(id, Instant::now());
                }
            } else {
                self.noble_effects.remove(&id);
                self.noble_started.remove(&id);
            }
        }
    }
}
#[test]
fn crowns_and_titles_follow_the_received_rank() {
    assert_eq!(insignia(12, 1232001), Some("SynQueens"));
    assert_eq!(insignia(12, 1231003), Some("SynKings"));
    assert_eq!(arrival("SynKings"), ["letter7", "coronet4"]);
    assert!(!title_finished(1.99, Some((0., 2.))));
    assert!(title_finished(2., Some((0., 2.))));
    assert!(!title_finished(2., None));
    assert_eq!(insignia(0, 1003), None);
    assert_eq!(insignia(1, 2002), Some("InsigniaNoble02s"));
}
