use super::*;
impl View {
    pub fn display_capacities(&self) -> [Option<u64>; 2] {
        self.status
            .as_ref()
            .map_or([None; 2], |s| self.vitals.maxima(s))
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
