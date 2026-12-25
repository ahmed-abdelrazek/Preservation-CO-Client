use super::*;
use crate::character::MonsterPower;

const STAR: &str = "battlelevstar";
const COMPARISON: &str = "@monster-power";

fn star_anchor(left: f32, top: f32) -> [f32; 2] {
    [left - 14., top + 1.]
}

pub(super) struct Comparison {
    key: (u32, MonsterPower, u32),
    width: f32,
    started: std::time::Instant,
}

// Conquer 0x4b64f3 / 0x4a504b, StrRes 100028.
pub(super) fn eligible(id: u32, name: &str) -> bool {
    matches!(id, 500001..=599999) || matches!(id, 400001..=499999) && !name.contains("Guard")
}

// 0x4b7d4f, StrRes 100161–100165. These are display values only.
fn comparison_text(monster: MonsterPower, power: u32) -> String {
    let stars = monster.stars;
    if power < stars {
        let percent = match stars - power {
            1..=4 => 10,
            5..=9 => 5,
            _ => 1,
        };
        return format!("{stars} Star [Low Battle Power: damage decreases to {percent}%]");
    }
    let bonus = u64::from(power - stars) * u64::from(monster.extra_exp) / 100;
    let message = format!("[Battle Power Bonus: EXP +{bonus:2}%]");
    if stars == 0 {
        message
    } else {
        format!("{stars} Star {message}")
    }
}

fn comparison_image(monster: MonsterPower, power: u32, scale: f32) -> Result<image::RgbaImage> {
    let text = comparison_text(monster, power);
    let font = crate::labels::font()?;
    let size = 12. * scale;
    let width = crate::labels::width_at(&font, &text, size) + 4. * scale;
    let mut image = image::RgbaImage::new(width.ceil() as u32, (18. * scale).ceil() as u32);
    let color = if power < monster.stars {
        [0; 3]
    } else {
        [255; 3]
    };
    crate::labels::write_sized(&mut image, &font, &text, [scale, scale], size, color);
    Ok(image)
}

impl Renderer {
    pub(super) fn draw_comparison(
        &mut self,
        assets: &mut Assets,
        id: u32,
        monster: MonsterPower,
        power: u32,
        [x, y]: [f32; 2],
        out: &mut Vec<Draw>,
    ) -> Result<()> {
        let key = (id, monster, power);
        if self.labels.comparison.as_ref().is_none_or(|c| c.key != key)
            || self.textures.id(COMPARISON).is_none()
        {
            let scale = self.scale.clamp(1., 4.);
            let image = comparison_image(monster, power, scale)?;
            sandbox_net::trace::line(format_args!(
                "monster_comparison={id} stars={} power={power} center={x},{y}",
                monster.stars
            ));
            let width = image.width() as f32 / scale;
            self.upload(COMPARISON, image);
            self.labels.comparison = Some(Comparison {
                key,
                width,
                started: std::time::Instant::now(),
            });
        }
        if let (Some(c), Some(texture)) = (&self.labels.comparison, self.textures.id(COMPARISON)) {
            let (width, started) = (c.width, c.started);
            let left = x - width * 0.5;
            let vertices = self.push_quad([left, y], [width, 18.], self.logical());
            out.push(Draw {
                texture,
                vertices,
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
            if monster.stars > 0 {
                self.draw_overlay_effect(assets, STAR, started, true, star_anchor(left, y), out);
            }
        }
        Ok(())
    }
}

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
    let effect = crate::character::CoolEffect::load(assets, &catalog, &textures, STAR.into())?;
    let mut strip = image::RgbaImage::from_pixel(480, 240, image::Rgba([92, 116, 99, 255]));
    for (row, (stars, power)) in [(0, 100), (100, 124), (100, 96), (100, 95), (100, 90)]
        .into_iter()
        .enumerate()
    {
        let label = comparison_image(
            MonsterPower {
                stars,
                extra_exp: 50,
            },
            power,
            1.,
        )?;
        let left = 240 - i64::from(label.width()) / 2;
        let y = row as i64 * 48 + 15;
        image::imageops::overlay(&mut strip, &label, left, y);
        if stars > 0 {
            let [sx, sy] = star_anchor(left as f32, 15.);
            let anchor = [sx + effect.offset[0], sy + effect.offset[1]];
            let fit = ([0., 0.], 1.);
            let batches = rank_sample(&effect, row as f32 * 0.165, fit, anchor);
            let bitmap = crate::paperdoll::render_batches(assets, batches, [480, 48])?;
            image::imageops::overlay(&mut strip, &bitmap, 0, y - 15);
        }
    }
    strip.save(dir.join("synthetic-monster-power.png"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monster_comparison_matches_native_thresholds_and_guard_filter() {
        for id in [400000, 500000, 600000, 1000000] {
            assert!(!eligible(id, "Birdman"));
        }
        assert!(!eligible(400001, "CityGuard"));
        assert!(eligible(500001, "CityGuard"));
        assert!(eligible(499999, "Birdman"));
        let mut monster = MonsterPower {
            stars: 100,
            extra_exp: 33,
        };
        for (power, percent) in [(99, 10), (96, 10), (95, 5), (91, 5), (90, 1)] {
            assert_eq!(
                comparison_text(monster, power),
                format!("100 Star [Low Battle Power: damage decreases to {percent}%]")
            );
        }
        assert_eq!(
            comparison_text(monster, 100),
            "100 Star [Battle Power Bonus: EXP + 0%]"
        );
        assert_eq!(
            comparison_text(monster, 105),
            "100 Star [Battle Power Bonus: EXP + 1%]"
        );
        monster.stars = 0;
        assert_eq!(
            comparison_text(monster, 100),
            "[Battle Power Bonus: EXP +33%]"
        );
    }

    #[test]
    fn supplied_monster_catalog_has_power_comparisons() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/5065"));
        if !root.is_dir() {
            return;
        }
        let mut assets = Assets::open(root).unwrap();
        let mut bytes = assets.read("ini/Monster.dat").unwrap();
        sandbox_data::dat::decrypt(&mut bytes, 0);
        let catalog = sandbox_data::ini::SectionCatalog::parse(&bytes);
        let entries: Vec<_> = catalog
            .sections()
            .iter()
            .filter_map(MonsterPower::parse)
            .collect();
        assert!(entries.iter().any(|m| m.extra_exp > 0));
        assert!(entries.iter().any(|m| m.stars > 0));
    }

    #[test]
    fn monster_power_needs_both_catalog_fields() {
        let data = sandbox_data::ini::SectionCatalog::parse(
            b"[a]\nBattleLev=0\nExtraExp=50\n[b]\nBattleLev=-1\nExtraExp=1\n[c]\nBattleLev=1\n",
        );
        assert_eq!(
            MonsterPower::parse(data.section("a").unwrap()),
            Some(MonsterPower {
                stars: 0,
                extra_exp: 50
            })
        );
        for name in ["b", "c"] {
            assert_eq!(MonsterPower::parse(data.section(name).unwrap()), None);
        }
    }
}
