use super::*;
impl View {
    pub fn display_capacities(&self) -> [Option<u64>; 2] {
        self.status
            .as_ref()
            .map_or([None; 2], |s| self.vitals.maxima(s))
    }
    pub fn training_level(&self) -> Option<f64> {
        let level = self.status.as_ref()?.character.level;
        let fraction = self
            .experience_values()
            .filter(|(_, max)| *max != 0)
            .map_or(0., |(n, d)| n as f64 / d as f64);
        Some(f64::from(level) + fraction)
    }
    pub(super) fn experience_values(&self) -> Option<(u64, u64)> {
        let s = self.status.as_ref()?;
        Some((
            *s.attributes.get(&5)?,
            self.experience.maximum(s.character.level)?,
        ))
    }
    pub(super) fn vertical(
        &self,
        image: &mut RgbaImage,
        art: (&str, usize),
        size: [u32; 2],
        origin: [i64; 2],
        range: (u64, u64),
    ) {
        let Some((crop, y_offset)) = vertical_slice(&self.art[art.0][art.1], size, range, false)
        else {
            return;
        };
        image::imageops::overlay(image, &crop, origin[0], origin[1] + y_offset);
    }
    pub(super) fn vertical_top_down(
        &self,
        image: &mut RgbaImage,
        art: (&str, usize),
        size: [u32; 2],
        origin: [i64; 2],
        range: (u64, u64),
    ) {
        let Some((crop, y_offset)) = vertical_slice(&self.art[art.0][art.1], size, range, true)
        else {
            return;
        };
        image::imageops::overlay(image, &crop, origin[0], origin[1] + y_offset);
    }
}
