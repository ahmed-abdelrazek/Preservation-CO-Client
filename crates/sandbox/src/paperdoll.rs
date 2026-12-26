//! Native idle portrait geometry shared by GPU rendering and headless evidence.
use crate::{
    action::Action,
    assets::{Assets, Result},
    character::Character,
    weapon_effects::Blend,
};
use image::RgbaImage;
pub const SIZE: [u32; 2] = [200, 260];
pub const ORIGIN: [i64; 2] = [40, 120];
/// Conquer.exe `0x44c398` -> `0x4ad244`: `FUN_004ad244(&hero, x + 80, y + 225, 150, -15)`.
const ANCHOR: [f32; 2] = [80.0, 225.0];
/// Fixed 150% portrait zoom (`150 * 0.7 / 100.0 = 1.05` over `0.75` base `vertices_in_view` scale).
const NATIVE_SCALE: f32 = 1.05 / 0.75;
#[derive(Clone, Copy)]
pub struct Fit {
    scale: f32,
    offset: [f32; 2],
}
impl Fit {
    pub fn new(character: &Character) -> Result<Self> {
        let mut bounds = [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ];
        // Validate non-empty finite portrait geometry across the idle cycle, then
        // apply the fixed native 150% zoom and feet anchor instead of auto-fitting.
        for sample in 0..32 {
            let seconds = character.duration(Action::Idle).as_secs_f32() * sample as f32 / 32.0;
            for part in character
                .parts
                .iter()
                .filter(|p| p.effect.is_none() && character.track_visible(p.track, Action::Idle))
            {
                for (p, _) in character.portrait_vertices(part, seconds) {
                    bounds[0] = bounds[0].min(p[0]);
                    bounds[1] = bounds[1].min(p[1]);
                    bounds[2] = bounds[2].max(p[0]);
                    bounds[3] = bounds[3].max(p[1]);
                }
            }
        }
        Self::native_for_bounds(bounds, character.display_scale)
    }
    fn native_for_bounds(bounds: [f32; 4], display_scale: f32) -> Result<Self> {
        if !bounds.iter().all(|v| v.is_finite()) || bounds[2] < bounds[0] || bounds[3] < bounds[1] {
            return Err("Invalid equipment portrait bounds".into());
        }
        Ok(Self {
            scale: NATIVE_SCALE / display_scale.max(0.05),
            offset: ANCHOR,
        })
    }
    fn vertex(self, p: [f32; 3], uv: [f32; 2], opacity: f32) -> crate::character::ParticleVertex {
        (
            [
                p[0] * self.scale + self.offset[0],
                p[1] * self.scale + self.offset[1],
                p[2],
            ],
            uv,
            opacity,
        )
    }
}
pub struct Batch {
    pub texture: String,
    pub vertices: Vec<crate::character::ParticleVertex>,
    pub blend: Blend,
    pub depth_write: bool,
}
pub fn sample(character: &Character, fit: Fit, seconds: f32) -> Vec<Batch> {
    let mut batches = Vec::new();
    // Establish body/weapon depth before the attached, non-depth-writing glow layers.
    for effects in [false, true] {
        for part in character.parts.iter().filter(|p| {
            p.effect.is_some() == effects && character.track_visible(p.track, Action::Idle)
        }) {
            let opacity = part.opacity(seconds);
            if opacity <= 0.0 {
                continue;
            }
            let vertices = character.portrait_vertices(part, seconds);
            batches.push(Batch {
                texture: part.texture.clone(),
                vertices: part
                    .mesh
                    .opaque_indices
                    .iter()
                    .chain(&part.mesh.alpha_indices)
                    .map(|i| {
                        let (p, uv) = vertices[*i as usize];
                        fit.vertex(p, uv, opacity)
                    })
                    .collect(),
                blend: part.effect.as_ref().map_or(Blend::Alpha, |e| e.blend),
                depth_write: !effects,
            });
        }
    }
    for effect in &character.particles {
        batches.push(Batch {
            texture: effect.texture.clone(),
            vertices: character
                .portrait_particles(effect, seconds)
                .into_iter()
                .map(|(p, uv, opacity)| fit.vertex(p, uv, opacity))
                .collect(),
            blend: effect.timing.blend,
            depth_write: false,
        });
    }
    batches
}
// Software rendering is used only by explicit headless exports, never by redraws.
pub fn render(
    assets: &mut Assets,
    character: &Character,
    fit: Fit,
    seconds: f32,
) -> Result<RgbaImage> {
    render_batches(assets, sample(character, fit, seconds), SIZE)
}
pub fn render_batches(
    assets: &mut Assets,
    batches: Vec<Batch>,
    size: [u32; 2],
) -> Result<RgbaImage> {
    if size.contains(&0) || size.iter().any(|n| *n > 2048) {
        return Err("Invalid effect preview dimensions".into());
    }
    let mut image = RgbaImage::new(size[0], size[1]);
    let mut depth = vec![f32::INFINITY; (size[0] * size[1]) as usize];
    for batch in batches {
        let texture = assets.image(&batch.texture)?;
        for v in batch.vertices.as_chunks::<3>().0.iter() {
            raster(
                &mut image,
                &mut depth,
                &texture,
                [(v[0].0, v[0].1), (v[1].0, v[1].1), (v[2].0, v[2].1)],
                batch.blend,
                batch.depth_write,
                [v[0].2, v[1].2, v[2].2],
            );
        }
    }
    Ok(image)
}
pub fn check(character: &Character) -> Result<()> {
    let fit = Fit::new(character)?;
    let mut previous = None;
    let mut animated = false;
    for fraction in [0.0, 0.125, 0.25, 0.5, 0.75, 0.875] {
        let seconds = character.duration(Action::Idle).as_secs_f32() * fraction;
        let batches = sample(character, fit, seconds);
        let body: Vec<_> = batches
            .iter()
            .filter(|b| b.blend == Blend::Alpha)
            .flat_map(|b| b.vertices.iter().map(|v| v.0))
            .collect();
        if body.is_empty()
            || batches.iter().flat_map(|b| &b.vertices).any(|(p, uv, a)| {
                !p.iter()
                    .chain(uv)
                    .chain(std::iter::once(a))
                    .all(|v| v.is_finite())
            })
        {
            return Err("Invalid animated equipment portrait geometry".into());
        }
        animated |= previous.as_ref().is_some_and(|p| *p != body);
        previous = Some(body);
    }
    if !animated {
        return Err("Equipment portrait idle track is static".into());
    }
    Ok(())
}

pub fn export(
    assets: &mut Assets,
    character: &Character,
    directory: &std::path::Path,
) -> Result<()> {
    let fit = Fit::new(character)?;
    let mut strip = RgbaImage::new(SIZE[0] * 6, SIZE[1]);
    for i in 0..6 {
        let seconds = i as f32 * character.duration(Action::Idle).as_secs_f32() / 6.0;
        let image = render(assets, character, fit, seconds)?;
        image.save(directory.join(format!("equipment-preview-{i}.png")))?;
        image::imageops::overlay(&mut strip, &image, i64::from(i * SIZE[0]), 0);
    }
    strip.save(directory.join("equipment-preview-sequence.png"))?;
    check(character)
}
type Vertex = ([f32; 3], [f32; 2]);
/// Explicit software fixture for the world pose/effect path, without GPU/input.
#[cfg(any(test, feature = "dev-checks"))]
pub fn export_cool(
    assets: &mut Assets,
    character: &Character,
    directory: &std::path::Path,
) -> Result<()> {
    if let Some(full) = &character.cool_full {
        let directory = directory.join("cool-full-set");
        std::fs::create_dir(&directory)?;
        let mut fixture = character.clone();
        fixture.cool = Some(full.clone());
        fixture.cool_full = None;
        export_cool(assets, &fixture, &directory)?;
    }
    let Some(effect) = &character.cool else {
        return Ok(());
    };
    let mut strip = RgbaImage::new(512 * 3, 512 * 3);
    for (i, seconds) in [
        0.,
        effect.delay + 0.1,
        effect.delay + 0.35,
        effect.delay + 0.6,
        effect.delay + 0.85,
        effect.delay + 1.1,
        effect.delay + 1.6,
        effect.delay + 2.6,
        effect.delay + effect.duration + 1.,
    ]
    .into_iter()
    .enumerate()
    {
        let image = cool_frame(assets, character, effect, seconds)?;
        image.save(directory.join(format!("cool-effect-{i}.png")))?;
        image::imageops::overlay(
            &mut strip,
            &image,
            ((i % 3) * 512) as i64,
            ((i / 3) * 512) as i64,
        );
    }
    strip.save(directory.join("cool-effect-sequence.png"))?;
    let layers: Vec<_> = effect.parts.iter().map(|p| {
        let samples = [0.,0.25,0.5,0.75,1.,1.5,2.,3.,4.].map(|time| {
            let v=character.vertices(p,time,Action::Social(sandbox_net::social::Social::Cool),0.,Some(1.));
            let min = [0,1,2].map(|axis|v.iter().map(|(p,_)|p[axis]).fold(f32::INFINITY,f32::min));
            let max = [0,1,2].map(|axis|v.iter().map(|(p,_)|p[axis]).fold(f32::NEG_INFINITY,f32::max));
            serde_json::json!({"time":time,"opacity":p.opacity(time),"min":min,"max":max})
        });
        serde_json::json!({"texture":p.texture,"mesh":p.mesh.name,"frames":p.local.as_ref().map(|m|m.frame_count),"bones":p.local.as_ref().map(|m|m.bone_count),"textureRows":p.mesh.texture_rows,"drawKeys":p.mesh.draw_keys,"alphaKeys":p.mesh.transparency_keys,"textureKeys":p.mesh.texture_keys,"bounds":[p.mesh.bounds_minimum,p.mesh.bounds_maximum],"samples":samples})
    }).collect();
    std::fs::write(
        directory.join("cool-layers.json"),
        serde_json::to_vec_pretty(&layers)?,
    )?;
    std::fs::write(
        directory.join("cool-effect.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"source":"original 3DEffect.ini / C3","effect":effect.name,"delaySeconds":effect.delay,"durationSeconds":effect.duration,"layers":effect.parts.iter().map(|p|serde_json::json!({"texture":p.texture,"vertexAlphaMin":p.mesh.vertices.iter().map(|v|v.colour>>24).min(),"vertexAlphaMax":p.mesh.vertices.iter().map(|v|v.colour>>24).max(),"rgb":p.mesh.vertices.iter().map(|v|v.colour&0xffffff).collect::<std::collections::BTreeSet<_>>()})).collect::<Vec<_>>(),"softwareFixture":true,"socketsOpened":false,"livePlayerChanged":false}),
        )?,
    )?;
    Ok(())
}
#[cfg(any(test, feature = "dev-checks"))]
fn cool_frame(
    assets: &mut Assets,
    character: &Character,
    effect: &crate::character::CoolEffect,
    seconds: f32,
) -> Result<RgbaImage> {
    let social = Action::Social(sandbox_net::social::Social::Cool);
    let (action, progress) = social.presentation(seconds, character.duration(social).as_secs_f32());
    let burst = effect
        .sample(social, Some(seconds))
        .map(|time| (effect, time));
    world_frame(
        &mut frame_textures(assets),
        character,
        seconds,
        action,
        0.,
        progress,
        burst,
    )
}

// Share decoded textures across a sheet, releasing them before the next appearance.
#[cfg(any(test, feature = "dev-checks"))]
fn frame_textures(assets: &mut Assets) -> impl FnMut(&str) -> Result<std::rc::Rc<RgbaImage>> + '_ {
    let mut images = std::collections::HashMap::<String, std::rc::Rc<RgbaImage>>::new();
    move |path| {
        if let Some(image) = images.get(path) {
            return Ok(image.clone());
        }
        let image = std::rc::Rc::new(assets.image(path)?);
        images.insert(path.to_owned(), image.clone());
        Ok(image)
    }
}

#[cfg(any(test, feature = "dev-checks"))]
fn world_frame(
    texture_for: &mut impl FnMut(&str) -> Result<std::rc::Rc<RgbaImage>>,
    character: &Character,
    seconds: f32,
    action: Action,
    facing: f32,
    progress: Option<f32>,
    burst: Option<(&crate::character::CoolEffect, f32)>,
) -> Result<RgbaImage> {
    let mut image = RgbaImage::from_pixel(512, 512, image::Rgba([24, 28, 32, 255]));
    let mut depth = vec![f32::INFINITY; 512 * 512];
    let convert = |p: [f32; 3]| [256. + p[0], 380. + p[1], p[2]];
    for (part, time) in character.parts.iter().map(|p| (p, seconds)).chain(
        burst
            .into_iter()
            .flat_map(|(effect, t)| effect.parts.iter().map(move |p| (p, t))),
    ) {
        let opacity = part.opacity(time);
        if !character.track_visible(part.track, action) || opacity <= 0. {
            continue;
        }
        let vertices = character.vertices(part, time, action, facing, progress);
        let texture = texture_for(&part.texture)?;
        for ids in part.projected_triangles(&vertices) {
            let v = ids
                .iter()
                .map(|i| vertices[*i as usize])
                .collect::<Vec<_>>();
            raster(
                &mut image,
                &mut depth,
                &texture,
                [
                    (convert(v[0].0), v[0].1),
                    (convert(v[1].0), v[1].1),
                    (convert(v[2].0), v[2].1),
                ],
                part.effect.as_ref().map_or(Blend::Alpha, |e| e.blend),
                part.effect.is_none(),
                [opacity; 3],
            );
        }
    }
    for (p, time) in character.particles.iter().map(|p| (p, seconds)).chain(
        burst
            .into_iter()
            .flat_map(|(effect, t)| effect.particles.iter().map(move |p| (p, t))),
    ) {
        let texture = texture_for(&p.texture)?;
        for v in character
            .particle_vertices(p, time, action, facing, progress)
            .as_chunks::<3>()
            .0
            .iter()
        {
            raster(
                &mut image,
                &mut depth,
                &texture,
                [
                    (convert(v[0].0), v[0].1),
                    (convert(v[1].0), v[1].1),
                    (convert(v[2].0), v[2].1),
                ],
                p.timing.blend,
                false,
                [v[0].2, v[1].2, v[2].2],
            );
        }
    }
    Ok(image)
}

/// Fixed camera and foot anchor for comparison with original world captures.
#[cfg(any(test, feature = "dev-checks"))]
pub fn export_world_poses(
    assets: &mut Assets,
    character: &Character,
    directory: &std::path::Path,
) -> Result<()> {
    let actions = [
        Action::Idle,
        Action::WalkLeft,
        Action::RunLeft,
        Action::Jump,
        Action::Attack,
        Action::Dead,
        Action::Corpse,
    ];
    let mut sheet = RgbaImage::new(8 * 256, (actions.len() as u32 + 1) * 256);
    let mut textures = frame_textures(assets);
    let mut samples = Vec::new();
    for (row, action) in std::iter::once(Action::Idle).chain(actions).enumerate() {
        for col in 0..8u32 {
            let direction = if row == 0 { col } else { 7 };
            let facing = -(direction as f32 + 1.) * std::f32::consts::FRAC_PI_4;
            let fraction = if row == 0 { 0. } else { col as f32 / 7. };
            let seconds = character.duration(action).as_secs_f32() * fraction;
            let frame = world_frame(
                &mut textures,
                character,
                seconds,
                action,
                facing,
                Some(fraction),
                None,
            )?;
            let tile = image::imageops::crop_imm(&frame, 128, 188, 256, 256);
            image::imageops::replace(&mut sheet, &*tile, i64::from(col) * 256, row as i64 * 256);
            samples.push(serde_json::json!({"row":row,"column":col,"action":action.catalog_id(),"direction":direction,"progress":fraction,"seconds":seconds}));
        }
    }
    sheet.save(directory.join("world-poses.png"))?;
    std::fs::write(
        directory.join("world-poses.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"softwareFixture":true,"tileSize":256,"anchor":[128,192],"samples":samples}),
        )?,
    )?;
    Ok(())
}

fn raster(
    image: &mut RgbaImage,
    depth: &mut [f32],
    texture: &RgbaImage,
    v: [Vertex; 3],
    blend: Blend,
    depth_write: bool,
    opacity: [f32; 3],
) {
    let edge = |a: [f32; 3], b: [f32; 3], p: [f32; 3]| {
        (p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])
    };
    let area = edge(v[0].0, v[1].0, v[2].0);
    if area.abs() < 0.001 || !area.is_finite() {
        return;
    }
    let min = [0, 1].map(|i| {
        v.iter()
            .map(|p| p.0[i])
            .fold(f32::INFINITY, f32::min)
            .floor()
            .max(0.0) as u32
    });
    let max = [0, 1].map(|i| {
        v.iter()
            .map(|p| p.0[i])
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil()
            .max(0.0)
            .min(if i == 0 {
                image.width()
            } else {
                image.height()
            } as f32) as u32
    });
    for y in min[1]..max[1] {
        for x in min[0]..max[0] {
            let p = [x as f32 + 0.5, y as f32 + 0.5, 0.0];
            let weights = [
                edge(v[1].0, v[2].0, p) / area,
                edge(v[2].0, v[0].0, p) / area,
                edge(v[0].0, v[1].0, p) / area,
            ];
            if weights.iter().any(|w| *w < 0.0) {
                continue;
            }
            let z = (0..3).map(|i| weights[i] * v[i].0[2]).sum::<f32>();
            let index = (y * image.width() + x) as usize;
            if z > depth[index] {
                continue;
            }
            let uv = [0, 1].map(|a| {
                (0..3)
                    .map(|i| weights[i] * v[i].1[a])
                    .sum::<f32>()
                    .clamp(0.0, 1.0)
            });
            let mut tex = *texture.get_pixel(
                (uv[0] * (texture.width() - 1) as f32) as u32,
                (uv[1] * (texture.height() - 1) as f32) as u32,
            );
            tex[3] = (f32::from(tex[3])
                * (0..3)
                    .map(|i| weights[i] * opacity[i])
                    .sum::<f32>()
                    .clamp(0.0, 1.0)) as u8;
            if tex[3] < 8 {
                continue;
            }
            // Straight-alpha compositing preserves the native translucent hair edges.
            let target = image.get_pixel_mut(x, y);
            // Match the GPU's LessEqual test and independent depth-write
            // flag. A translucent effect can use the body's blend mode.
            if depth_write {
                depth[index] = z;
            }
            match blend {
                Blend::Alpha => {
                    image::Pixel::blend(target, &tex);
                }
                _ => {
                    let old_alpha = f32::from(target[3]) / 255.0;
                    let mut light = [0.0_f32; 3];
                    for c in 0..3 {
                        let factor = if blend == Blend::ColorAdditive {
                            tex[c]
                        } else {
                            tex[3]
                        };
                        light[c] = f32::from(tex[c]) * f32::from(factor) / 255.0;
                    }
                    // PNGs cannot encode additive blending. Preserve coverage
                    // from emitted color, never opaque black particle canvases.
                    let alpha = old_alpha.max(light.iter().copied().fold(0.0, f32::max) / 255.0);
                    if alpha > 0.0 {
                        for c in 0..3 {
                            target[c] = ((f32::from(target[c]) * old_alpha + light[c]) / alpha)
                                .min(255.0) as u8;
                        }
                        target[3] = (alpha * 255.0).round() as u8;
                    }
                }
            }
        }
    }
}
#[cfg(test)]
#[path = "tests/paperdoll.rs"]
mod tests;
