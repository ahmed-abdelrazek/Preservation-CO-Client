use super::{Action, Character, SectionCatalog};
use sandbox_data::ini::IniSection;

#[derive(Clone, Default)]
pub(super) struct Controls(Vec<(Action, Curve)>);

#[derive(Clone)]
struct Curve(Vec<(u32, u32)>);

impl Controls {
    pub(super) fn parse(bytes: &[u8], body: u32, weapon: u32) -> Self {
        if bytes.len() > 256 * 1024 {
            return Self::default();
        }
        let catalog = SectionCatalog::parse(bytes);
        let mut controls = Self::default();
        for action in Action::ALL {
            if let Action::FlightAir(_) = action {
                let key = |mesh| format!("{mesh:04}{weapon:03}{:03}", action.catalog_id());
                if let Some(curve) = catalog
                    .section(&key(body))
                    .or_else(|| catalog.section(&key(999)))
                    .and_then(Curve::parse)
                {
                    controls.0.push((action, curve));
                }
            }
        }
        controls
    }
}

impl Curve {
    fn parse(section: &IniSection) -> Option<Self> {
        let number = |key: &str| section.first(key)?.trim().parse::<u32>().ok();
        let count = number("Section")?;
        if !(1..=7).contains(&count) {
            return None;
        }
        let mut points = Vec::new();
        let mut last = (0, 0);
        for i in 0..count {
            let t = number(&format!("TimePercent{i}"))?;
            let m = number(&format!("MovePercent{i}"))?;
            if t <= last.0 || t > 100 || m < last.1 || m > 100 {
                return None;
            }
            last = (t, m);
            points.push(last);
        }
        (last == (100, 100)).then_some(Self(points))
    }

    // Conquer.exe 0x4a3d20 rounds the local time percentage before
    // truncating the resulting movement percentage.
    fn percent(&self, elapsed: u64, duration: u64) -> u32 {
        let mut start = 0;
        let mut origin = 0;
        for &(time, movement) in &self.0 {
            let end = duration * u64::from(time) / 100;
            if elapsed * 100 / duration < u64::from(time) {
                let span = (end - start).max(1);
                let local = ((elapsed - start) * 100 + span / 2) / span;
                return origin + (movement - origin) * local.min(100) as u32 / 100;
            }
            start = end;
            origin = movement;
        }
        100
    }
}

impl Character {
    pub(crate) fn flight_position(
        &self,
        action: Action,
        elapsed: f32,
        from: [f32; 2],
        to: [f32; 2],
    ) -> [f32; 2] {
        let ms = |seconds: f32| (seconds * 1000.).round() as u64;
        let duration = ms(self.duration(action).as_secs_f32()).max(1);
        let elapsed = ms(elapsed);
        if elapsed >= duration {
            return to;
        }
        // 0x4a3d20 interpolates projected offsets, not fractional tiles.
        // 0x4ebd3e compares two truncations, including for negative travel.
        let control = self
            .flight
            .0
            .iter()
            .find(|(a, _)| *a == action)
            .map(|(_, curve)| curve.percent(elapsed, duration));
        let pixels = |delta: f32| {
            let d = f64::from(delta);
            let value = match control {
                Some(percent) => d * f64::from(percent) * 0.01,
                None => d * elapsed as f64 / duration as f64,
            };
            value.trunc().max((value + 0.5).trunc()) as f32
        };
        let dx = to[0] - from[0];
        let dy = to[1] - from[1];
        let x = pixels((dx - dy) * 32.) / 64.;
        let y = pixels((dx + dy) * 16.) / 32.;
        [from[0] + y + x, from[1] + y - x]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_body_wins_and_bad_sections_are_ignored() {
        let generic = "[0999000340]\nSection=1\nTimePercent0=100\nMovePercent0=100\n";
        let specific = "[0148000340]\nSection=2\nTimePercent0=10\nMovePercent0=2\nTimePercent1=100\nMovePercent1=100\n";
        let data = format!("{generic}{specific}");
        let sample = |body| {
            Controls::parse(data.as_bytes(), body, 0).0[0]
                .1
                .percent(100, 1000)
        };
        assert_eq!(sample(104), 10);
        assert_eq!(sample(148), 2);
        for (field, bad) in [
            ("TimePercent0=10", "TimePercent0=100"),
            ("MovePercent0=2", "MovePercent0=101"),
            ("Section=2", "Section=8"),
            ("Section=2", "Section=0"),
        ] {
            let bytes = data.replace(field, bad);
            assert!(Controls::parse(bytes.as_bytes(), 148, 0).0.is_empty());
        }
    }
}
