// Scene magnification is presentation-only; movement remains in map coordinates.
#[derive(Default)]
pub struct SceneZoom {
    steps: f32,
}

impl SceneZoom {
    pub fn scroll(&mut self, lines: f32) {
        if lines.is_finite() {
            self.steps = (self.steps + lines).clamp(0.0, 15.0);
        }
    }

    pub fn factor(&self) -> f32 {
        1.0 + self.steps * 0.1
    }

    pub fn unzoom_about(&self, point: [f32; 2], anchor: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| {
            let center = anchor[i];
            center + (point[i] - center) / self.factor()
        })
    }
}

#[cfg(test)]
#[path = "tests/scene_zoom.rs"]
mod tests;
