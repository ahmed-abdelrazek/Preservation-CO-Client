// Scene magnification is presentation-only; movement remains in map coordinates.
#[derive(Clone, Copy, Default)]
pub struct SceneZoom {
    steps: f32,
}

/// Input can arrive after a wheel or movement update but before the next
/// presentation. Keep all components of the displayed transform together.
#[derive(Clone, Copy)]
pub struct PresentedView {
    pub map: u32,
    pub camera: [f32; 2],
    pub anchor: [f32; 2],
    pub zoom: SceneZoom,
    pub hero_bounds: [f32; 4],
}

impl PresentedView {
    pub fn point(&self, point: [f32; 2]) -> [f32; 2] {
        self.zoom.unzoom_about(point, self.anchor)
    }

    pub fn map_point(&self, point: [f32; 2]) -> [f32; 2] {
        let unzoomed = self.point(point);
        [unzoomed[0] + self.camera[0], unzoomed[1] + self.camera[1]]
    }
}

impl SceneZoom {
    pub fn scroll(&mut self, lines: f32) {
        if lines.is_finite() {
            // Conquer.exe 0x479435 scales [esi+0x90110] between 256 (100%) and
            // 512 (200%) in steps of 32 (12.5%).
            self.steps = (self.steps + lines).clamp(0.0, 8.0);
        }
    }

    pub fn factor(&self) -> f32 {
        1.0 + self.steps * 0.125
    }

    pub fn unzoom_about(&self, point: [f32; 2], anchor: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| {
            let center = anchor[i];
            center + (point[i] - center) / self.factor()
        })
    }
}

/// Conquer 0x481933 updates +0x58/+0x5c in 20-pixel bands. The
/// bottom band starts 50 pixels earlier to allow for the footer.
pub(crate) fn pan_camera(
    pan: &mut [f32; 2],
    cursor: [f32; 2],
    viewport: [f32; 2],
    elapsed: std::time::Duration,
) {
    if !inside_view(cursor, viewport) || elapsed > crate::simulation_clock::MAX_GAP {
        return;
    }
    // Approximate the recorded client's cadence independently of redraws.
    let ticks = elapsed.as_secs_f32().min(0.1) * 38.;
    let band = |distance: i32| (6 - distance / 20).max(0);
    let [x, y] = cursor.map(|v| v as i32);
    let [w, h] = viewport.map(|v| v as i32);
    let dx = band(w - x) - band(x);
    let dy = band(h - 50 - y) - band(y);
    pan[0] = (pan[0] + dx as f32 * ticks).clamp(-356., 356.);
    pan[1] = (pan[1] + dy as f32 * ticks).clamp(-172., 192.);
}

pub(crate) fn inside_view(point: [f32; 2], viewport: [f32; 2]) -> bool {
    (0.0..viewport[0]).contains(&point[0]) && (0.0..viewport[1]).contains(&point[1])
}

#[cfg(test)]
#[path = "tests/scene_zoom.rs"]
mod tests;
