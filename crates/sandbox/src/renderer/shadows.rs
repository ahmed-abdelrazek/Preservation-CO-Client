use super::*;

/// 5065 0x4a451e..0x4a4637 fades the simple shadow in whole alpha steps
/// before applying the bitmap multiplier. The body has a shorter fade.
pub(super) fn simple_opacity(elapsed: std::time::Duration) -> f32 {
    let alpha = 255u128.saturating_sub(elapsed.as_millis() / 20);
    (alpha * 7 / 10) as f32 / 255.
}

// Invert the 45-degree actor projection, then shear by height along
// the ground. The chosen light direction is a rendering approximation.
fn project(p: [f32; 3], origin: [f32; 2], ground: [f32; 2], size: [f32; 2]) -> [f32; 2] {
    let x = (p[0] + 1.) * size[0] * 0.5 - origin[0];
    let y = (1. - p[1]) * size[1] * 0.5 - origin[1];
    let depth = (p[2] - 0.5) * 2000.;
    let height = (-(y + depth) * std::f32::consts::FRAC_1_SQRT_2).max(0.);
    [
        ground[0] + x - height * 0.46,
        ground[1] + (y - depth) * 0.5 + height * 0.19,
    ]
}
impl Renderer {
    pub(super) fn project_shadow(
        &mut self,
        meshes: &[Draw],
        origin: [f32; 2],
        ground: [f32; 2],
        opacity: f32,
        draws: &mut Vec<Draw>,
    ) {
        const BLACK: &str = "@shadow-ink";
        let black_id = self.textures.id(BLACK).or_else(|| {
            self.upload(
                BLACK,
                image::RgbaImage::from_pixel(1, 1, image::Rgba([0, 0, 0, 255])),
            )
        });
        let size = self.logical();
        let start = self.scratch.arena.len();
        let total_tris = meshes
            .iter()
            .filter(|m| m.depth_write)
            .map(|m| m.vertices.len() / 3)
            .sum::<usize>()
            .min(16_384);
        let mut tri_count = 0usize;
        'meshes: for mesh in meshes.iter().filter(|m| m.depth_write) {
            let mut i = mesh.vertices.start;
            while i + 3 <= mesh.vertices.end {
                // Strictly increasing depth makes the first triangle at each
                // pixel win, so overlapping limbs only darken the floor once.
                if tri_count >= total_tris {
                    break 'meshes;
                }
                let z = tri_count as f32 / total_tris.max(1) as f32;
                tri_count += 1;
                let tri = [
                    self.scratch.arena[i],
                    self.scratch.arena[i + 1],
                    self.scratch.arena[i + 2],
                ];
                for v in tri {
                    self.scratch.arena.push(Vertex {
                        brightness: 1.0,
                        position: clip(project(v.position, origin, ground, size), z, size),
                        uv: [0.5, 0.5],
                        opacity: opacity * 0.35,
                    });
                }
                i += 3;
            }
        }
        let end = self.scratch.arena.len();
        if end > start
            && let Some(texture) = black_id
        {
            draws.push(Draw {
                texture,
                vertices: start..end,
                depth_test: true,
                depth_write: true,
                depth_group: u64::MAX,
                scissor: None,
                blend: Blend::Alpha,
            });
        }
    }
}
#[test]
fn shadow_feet_stay_at_ground_during_jump() {
    let size = [1024., 768.];
    let ground = [512., 384.];
    let origin = [512., 320.];
    assert_eq!(
        project(clip(origin, 0.5, size), origin, ground, size),
        ground
    );
    let top = project(clip([512., 250.], 0.465, size), origin, ground, size);
    assert!(top[0] < ground[0] && top[1] > ground[1]);
}
