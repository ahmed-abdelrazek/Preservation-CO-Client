//! Presentation of the map flags dispatched by Conquer 0x493175.
use super::*;

#[derive(Default)]
pub(super) struct Pulse {
    shake: Option<Instant>,
    dim: Option<Instant>,
}

impl Scene {
    pub(super) fn update_map_pulse(&mut self, now: Instant) {
        let Some(magic) = &self.magic else { return };
        for (_, start, event) in self.events.iter().rev() {
            let sandbox_net::combat::Event::Spell(p) = event else {
                continue;
            };
            let Some(age) = now.checked_duration_since(*start) else {
                continue;
            };
            if age.as_secs() >= 6 {
                continue;
            }
            let Some(d) = magic.records.get(&(p.skill.into(), p.level.into())) else {
                continue;
            };
            if !shows_presentation(d) || !matches!(d.playback(), 1..=3) {
                continue;
            }
            let flags = d.map_effect_flags();
            // Keep the original receipt time even when the bounded history
            // evicts an active effect or the same event is replayed next frame.
            if flags & 1 != 0 {
                self.map_pulse.shake = self.map_pulse.shake.max(Some(*start));
            }
            if flags & 2 != 0 {
                self.map_pulse.dim = self.map_pulse.dim.max(Some(*start));
            }
        }
    }

    /// Camera displacement after clamping and map brightness in sRGB bytes.
    pub fn map_effects_at(&self, now: Instant) -> ([f32; 2], u8) {
        let age =
            |start: Option<Instant>| now.checked_duration_since(start?).map(|d| d.as_millis());
        // 0x4828e7 includes tick 60 and stops on tick 61.
        let shift = match age(self.map_pulse.shake).map(|ms| ms / 50) {
            Some(tick @ 0..=60) => [[-8., 0.], [8., 0.], [0., -8.], [0., 8.]][tick as usize % 4],
            _ => [0.; 2],
        };
        // 0x4829d4 truncates the channel change before applying it.
        let shade = match age(self.map_pulse.dim) {
            Some(ms @ 0..=1999) => 255 - (221 * ms / 2000) as u8,
            Some(2000..=3999) => 34,
            Some(ms @ 4000..=5999) => 34 + (221 * (ms - 4000) / 2000) as u8,
            _ => 255,
        };
        (shift, shade)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_net::combat::{Event, SpellEffect};
    use std::time::Duration;

    #[test]
    fn rocket_shake_and_map_dimming_have_independent_clocks() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut scene = Scene::default();
        let mut catalog = sandbox_data::magic::Catalog {
            records: BTreeMap::new(),
        };
        for (id, flags) in [(10173, 1), (10183, 3), (10182, 1)] {
            let mut raw = vec![0; 1584];
            raw[140] = 3;
            raw[1572] = flags;
            if id == 10182 {
                raw[75] = 0x10;
            }
            catalog.records.insert(
                (id, 0),
                sandbox_data::magic::Definition {
                    identity: id,
                    name: String::new(),
                    level: 0,
                    raw,
                },
            );
        }
        scene.magic = Some(std::sync::Arc::new(catalog));
        let cast = |skill| {
            Event::Spell(SpellEffect {
                actor: 42,
                position: [5, 5],
                source_position: None,
                skill,
                level: 0,
                targets: vec![],
                raw: vec![],
            })
        };
        scene.events.push((1, start, cast(10183)));
        scene.update_map_pulse(start);
        for (ms, expected) in [
            (0, [-8., 0.]),
            (49, [-8., 0.]),
            (50, [8., 0.]),
            (100, [0., -8.]),
            (150, [0., 8.]),
            (3049, [-8., 0.]),
            (3050, [0., 0.]),
        ] {
            assert_eq!(scene.map_effects_at(at(ms)).0, expected);
        }
        scene.events.push((2, at(3100), cast(10182)));
        scene.update_map_pulse(at(3100));
        assert_eq!(scene.map_effects_at(at(3100)), ([0., 0.], 34));
        scene.events.push((3, at(4000), cast(10173)));
        scene.update_map_pulse(at(4000));
        scene.events.clear();
        assert_eq!(scene.map_effects_at(at(4000)), ([-8., 0.], 34));
        for (ms, expected) in [
            (0, 255),
            (1000, 145),
            (2000, 34),
            (3999, 34),
            (5000, 144),
            (6000, 255),
        ] {
            assert_eq!(scene.map_effects_at(at(ms)).1, expected);
        }
        assert_eq!(scene.map_effects_at(at(7050)), ([0.; 2], 255));
    }
}
