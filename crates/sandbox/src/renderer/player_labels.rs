use super::*;

// Conquer 0x4b64f3 draws both decorations with the expanded name on hover.
// The recording at 330.93s has a 32px face and about a 40px luminous crown.
// Account for transparent margins and sparks around the 40px crown.
const RANK_SIZE: f32 = 53.;
pub(super) fn effect_fit(
    effect: &crate::character::CoolEffect,
    diameter: f32,
    include_glow: bool,
) -> ([f32; 2], f32) {
    let mut alpha_bounds = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    let mut all_bounds = alpha_bounds;
    let span = effect.duration.clamp(0.5, 8.);
    for step in 0..12 {
        for batch in crate::world_effects::Model::sample_oriented(
            &effect.parts,
            &effect.particles,
            span * step as f32 / 12.,
            true,
            0.,
        ) {
            for (p, _, _) in &batch.vertices {
                all_bounds[0] = all_bounds[0].min(p[0]);
                all_bounds[1] = all_bounds[1].min(p[1]);
                all_bounds[2] = all_bounds[2].max(p[0]);
                all_bounds[3] = all_bounds[3].max(p[1]);
                if batch.blend == Blend::Alpha {
                    alpha_bounds[0] = alpha_bounds[0].min(p[0]);
                    alpha_bounds[1] = alpha_bounds[1].min(p[1]);
                    alpha_bounds[2] = alpha_bounds[2].max(p[0]);
                    alpha_bounds[3] = alpha_bounds[3].max(p[1]);
                }
            }
        }
    }
    let bounds = if !include_glow && alpha_bounds.iter().all(|v| v.is_finite()) {
        alpha_bounds
    } else {
        all_bounds
    };
    if bounds.iter().any(|v| !v.is_finite()) {
        return ([0., 0.], 1.);
    }
    let extent = (bounds[2] - bounds[0]).max(bounds[3] - bounds[1]).max(1.);
    (
        [(bounds[0] + bounds[2]) * 0.5, (bounds[1] + bounds[3]) * 0.5],
        (diameter / extent).clamp(0.02, 4.),
    )
}
fn rank_sample(
    effect: &crate::character::CoolEffect,
    seconds: f32,
    (center, scale): ([f32; 2], f32),
    anchor: [f32; 2],
) -> Vec<crate::paperdoll::Batch> {
    let mut batches = crate::world_effects::Model::sample_oriented(
        &effect.parts,
        &effect.particles,
        seconds,
        true,
        0.,
    );
    for batch in &mut batches {
        for (p, _, _) in &mut batch.vertices {
            p[0] = anchor[0] + (p[0] - center[0]) * scale;
            p[1] = anchor[1] + (p[1] - center[1]) * scale;
        }
    }
    batches
}
impl Renderer {
    pub(super) fn draw_player_title(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        id: u32,
        name: &str,
        [x, y]: [f32; 2],
        out: &mut Vec<Draw>,
    ) -> Result<()> {
        let actors = &scene.npcs.actors;
        let look = if id == scene.npcs.local_identity {
            actors.hero_lookface
        } else {
            actors.records.get(&id).map_or(0, |a| a.spawn.lookface)
        };
        let viewport = self.logical();
        let half = crate::labels::player_name_width(name)? * 0.5;
        if look >= 10000 {
            let path = format!("data/PlayerFace/{}.dds", (look / 10000) % 1000);
            if let Some(texture) = self.texture(assets, &path) {
                let vertices = self.push_quad([x - half - 34., y - 18.], [32., 32.], viewport);
                out.push(Draw {
                    texture,
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: Blend::Alpha,
                });
            }
        }
        let Some(&(key, started)) = actors.noble_effects.get(&id) else {
            return Ok(());
        };
        let Some(effect) = actors.effects.get(key) else {
            return Ok(());
        };
        let fit = *self
            .status_fit
            .entry(format!("rank/{key}"))
            .or_insert_with(|| effect_fit(effect, RANK_SIZE, true));
        for batch in rank_sample(
            effect,
            started.elapsed().as_secs_f32(),
            fit,
            [x + half + 20., y],
        ) {
            if let Some(texture) = self.texture(assets, &batch.texture) {
                let vertices =
                    self.push_vertices(batch.vertices.into_iter().map(|(p, uv, opacity)| Vertex {
                        brightness: 1.0,
                        position: clip([p[0], p[1]], 0.5, viewport),
                        uv,
                        opacity,
                    }));
                out.push(Draw {
                    texture,
                    vertices,
                    depth_test: false,
                    depth_write: false,
                    depth_group: 0,
                    scissor: None,
                    blend: batch.blend,
                });
            }
        }
        Ok(())
    }
}

#[cfg(any(test, feature = "dev-checks"))]
pub(crate) fn export_titles(assets: &mut Assets, dir: &std::path::Path) -> Result<()> {
    let catalog = crate::weapon_effects::Catalog::load(assets)?;
    let textures = sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
    let mut strip = image::RgbaImage::new(7 * 96, 4 * 80);
    for (col, key) in [
        "InsigniaNoble02s",
        "InsigniaNoble03s",
        "InsigniaNoble04s",
        "InsigniaNoble05s",
        "InsigniaNoble06s",
        "SynKings",
        "SynQueens",
    ]
    .into_iter()
    .enumerate()
    {
        let effect = crate::character::CoolEffect::load(assets, &catalog, &textures, key.into())?;
        let fit = effect_fit(&effect, RANK_SIZE, true);
        for row in 0..4 {
            let batches = rank_sample(&effect, row as f32 * 0.132, fit, [48., 40.]);
            let bitmap = crate::paperdoll::render_batches(assets, batches, [96, 80])?;
            image::imageops::overlay(&mut strip, &bitmap, col as i64 * 96, row * 80);
        }
    }
    strip.save(dir.join("synthetic-rank-hover.png"))?;
    let mut world = image::RgbaImage::new(3 * 320, 300);
    for (key, y) in [("letter7", 75.), ("coronet4", 220.)] {
        let e = crate::character::CoolEffect::load(assets, &catalog, &textures, key.into())?;
        for col in 0..3 {
            let batches = rank_sample(
                &e,
                e.duration * (0.2 + 0.25 * col as f32),
                ([0., 0.], crate::actors::NOBLE_SCALE),
                [160., y],
            );
            let bitmap = crate::paperdoll::render_batches(assets, batches, [320, 300])?;
            image::imageops::overlay(&mut world, &bitmap, col * 320, 0);
        }
    }
    world.save(dir.join("synthetic-rank-world.png"))?;
    Ok(())
}
