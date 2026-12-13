//! Windows display scaling.
//!
//! The client lays out and handles input in logical units (`physical / scale`)
//! and the GPU maps them onto the physical surface, so the game keeps the same
//! apparent size at 100%, 125% or 150% display scaling instead of shrinking on
//! denser screens.

/// Scale factors that are not finite or not positive fall back to 1.0; absurd
/// values are clamped so a driver glitch cannot make the viewport collapse.
pub fn clamp_scale(scale: f64) -> f64 {
    if scale.is_finite() && scale > 0.0 {
        scale.clamp(0.5, 8.0)
    } else {
        1.0
    }
}

/// Physical window size in pixels -> logical size.
pub fn logical_size(physical: [u32; 2], scale: f64) -> [f32; 2] {
    let scale = clamp_scale(scale);
    [
        (f64::from(physical[0]) / scale) as f32,
        (f64::from(physical[1]) / scale) as f32,
    ]
}

/// Physical pointer position -> logical position.
pub fn to_logical(point: [f64; 2], scale: f64) -> [f32; 2] {
    let scale = clamp_scale(scale);
    [(point[0] / scale) as f32, (point[1] / scale) as f32]
}

#[cfg(test)]
#[path = "tests/display_scale.rs"]
mod tests;
