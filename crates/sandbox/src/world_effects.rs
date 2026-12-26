//! Authored stationary map effects. Trigger portals remain network/DMap owned.
use crate::{
    assets::{Assets, Result},
    character::{Part, ParticleVertex},
    paperdoll::Batch,
    weapon_effects::{self, ParticleEffect},
};
use sandbox_data::{c3::Vector3, ini::IdPathCatalog, map::DMap};
use std::sync::Arc;
pub struct Model {
    #[cfg_attr(not(any(test, feature = "dev-checks")), allow(dead_code))]
    pub name: String,
    parts: Vec<Part>,
    particles: Vec<ParticleEffect>,
}
pub struct Instance {
    pub position: [f32; 2],
    pub model: Arc<Model>,
    pub rotation: f32,
    pub scale: [f32; 3],
}
pub fn load(assets: &mut Assets, map: &DMap) -> Result<Vec<Instance>> {
    if map.portals.is_empty()
        && map.effect_objects.is_empty()
        && map.transformed_effect_objects.is_empty()
    {
        return Ok(Vec::new());
    }
    if map.portals.len() > 1024 {
        return Err("Too many stationary portal effects".into());
    }
    let catalog = weapon_effects::Catalog::load(assets)?;
    let textures = IdPathCatalog::parse(&assets.read("ini/3DTexture.ini")?);
    let mut instances = Vec::new();
    let mut cache: std::collections::HashMap<String, Option<Arc<Model>>> =
        std::collections::HashMap::new();
    // Conquer.exe 0x48cc76 reads each 12-byte DMap portal and creates
    // the Exit effect at its projected coordinates, with persistent looping.
    // It does not use the decorative wave/flying DMap effects as portals.
    if !map.portals.is_empty() {
        let (parts, particles) = full_size(catalog.named(assets, "Exit", 0, &textures)?);
        let model = Arc::new(Model {
            name: "Exit".into(),
            parts,
            particles,
        });
        cache.insert("Exit".into(), Some(model.clone()));
        for portal in &map.portals {
            if portal.x < 0
                || portal.y < 0
                || portal.x as u32 >= map.width
                || portal.y as u32 >= map.height
            {
                return Err("Portal effect position outside map".into());
            }
            instances.push(Instance {
                position: [portal.x as f32, portal.y as f32],
                model: model.clone(),
                rotation: 0.0,
                scale: [1.0, 1.0, 1.0],
            });
        }
    }
    let mut load_decorative = |assets: &mut Assets, name: &str| -> Option<Arc<Model>> {
        if let Some(entry) = cache.get(name) {
            return entry.clone();
        }
        let loaded = match catalog.named(assets, name, 0, &textures).map(full_size) {
            Ok((parts, particles)) => Some(Arc::new(Model {
                name: name.to_owned(),
                parts,
                particles,
            })),
            Err(error) => {
                eprintln!("Decorative DMap effect {name:?} unavailable: {error}");
                None
            }
        };
        cache.insert(name.to_owned(), loaded.clone());
        loaded
    };
    for object in map.effect_objects.iter().take(1024) {
        if let Some(model) = load_decorative(assets, &object.effect) {
            instances.push(Instance {
                position: object.map_position(map.width),
                model,
                rotation: 0.0,
                scale: [1.0, 1.0, 1.0],
            });
        }
    }
    for object in map.transformed_effect_objects.iter().take(1024) {
        if let Some(model) = load_decorative(assets, &object.effect) {
            let transform = object.transform();
            instances.push(Instance {
                position: object.map_position(map.width),
                model,
                rotation: transform.horizontal_radians,
                scale: transform
                    .scale
                    .map(|s| if s.is_finite() && s != 0.0 { s } else { 1.0 }),
            });
        }
    }
    Ok(instances)
}
#[test]
fn role_effect_coverage() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/3DEffect.ini").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let catalog = weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures = IdPathCatalog::parse(&assets.read("ini/3DTexture.ini").unwrap());
    // Quarter-size casts keep the long rays inside the diagnostic canvas.
    for (name, time, looping, scale, expected_pixels, expected_alpha) in [
        ("LevelUp", 0.396, false, 1., 106569., 32.4),
        ("Tornado", 0.8, true, 1., 4457., 62.1),
        ("SuperSoldier", 0.14, true, 1., 5805., 26.8),
        ("SuperXp", 1.36, false, 0.25, 24632., 38.8),
        ("SuperXp-3", 1.36, false, 0.25, 24632., 38.8),
    ] {
        let effect =
            crate::character::CoolEffect::load(&mut assets, &catalog, &textures, name.into())
                .unwrap();
        let mut batches = Model::sample_parts(&effect.parts, &effect.particles, time, looping);
        for batch in &mut batches {
            for (p, _, _) in &mut batch.vertices {
                p[0] = p[0] * scale + 384.;
                p[1] = p[1] * scale + 450.;
            }
        }
        let image = crate::paperdoll::render_batches(&mut assets, batches, [768, 768]).unwrap();
        let mut min = [768; 2];
        let mut max = [0; 2];
        let mut pixels = 0.;
        let mut sum = 0.;
        for (x, y, p) in image.enumerate_pixels().filter(|(_, _, p)| p[3] > 0) {
            min = [min[0].min(x), min[1].min(y)];
            max = [max[0].max(x), max[1].max(y)];
            pixels += 1.;
            sum += f64::from(p[3]);
        }
        assert!(pixels > 0., "{name}");
        let alpha = sum / (pixels * 2.55);
        println!(
            "{name} {}x{} pixels {pixels} alpha {alpha:.2}%",
            max[0] + 1 - min[0],
            max[1] + 1 - min[1]
        );
        assert!(
            (pixels / expected_pixels - 1.).abs() < 0.02,
            "{name}: {pixels}"
        );
        assert!((alpha - expected_alpha).abs() < 0.5, "{name}: {alpha}");
    }
}
#[test]
fn installed_rebirth_and_mesh_profiles() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/3DEffect.ini").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let catalog = weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures = IdPathCatalog::parse(&assets.read("ini/3DTexture.ini").unwrap());
    let mut load = |name: &str| {
        crate::character::CoolEffect::load(&mut assets, &catalog, &textures, name.into()).unwrap()
    };
    let effect = load(weapon_effects::SECOND_REBIRTH);
    assert_eq!(effect.parts.len(), 5);
    assert_eq!(effect.role_time(f32::NAN, true), None);
    assert_eq!(effect.role_time(effect.duration, true), None);
    assert_eq!(effect.role_time(effect.duration + 2.99, true), None);
    assert_eq!(
        effect.role_time(effect.duration + 3., true),
        Some((0., false))
    );
    assert_eq!(effect.role_time(effect.duration + 3., false), None);
    for (name, count) in [
        ("goldendragon", 8),
        ("phoenix", 2),
        ("fastflash", 4),
        ("goldenkylin", 2),
        ("purpleray", 3),
        ("warrior-s", 2),
        ("fighter", 18),
        ("fighter-s", 11),
        ("archer-s", 12),
        ("taoist", 6),
        ("taoist-s", 3), // The other ten layers are SHAP ribbons.
    ] {
        let effect = load(name);
        assert_eq!(
            effect
                .parts
                .iter()
                .filter(|p| p.effect.as_ref().unwrap().cull_clockwise)
                .count(),
            count,
            "{name}"
        );
        assert!(effect.particles.iter().all(|p| !p.timing.cull_clockwise));
        if name == "goldendragon" {
            assert_eq!(effect.parts.len(), 16);
        }
        if name == "taoist-s" {
            assert_eq!(effect.parts.len(), 13);
        }
    }
}

#[test]
fn pigeon_authored_flight() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/3DEffect.ini").exists() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let catalog = weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures = IdPathCatalog::parse(&assets.read("ini/3DTexture.ini").unwrap());
    let e = crate::character::CoolEffect::load(&mut assets, &catalog, &textures, "Pigeon".into())
        .unwrap();
    assert_eq!((e.parts.len(), e.particles.len()), (2, 2));
    assert!((e.duration - 2.925).abs() < 0.001);
    assert_eq!(e.offset, [0., 37.]);
    for (fraction, range) in [
        (0.2, 40.0..187.),
        (0.5, 1000.0..1134.),
        (0.6, 1213.0..1347.),
    ] {
        let batches = Model::sample_parts(&e.parts, &e.particles, fraction * e.duration, false);
        assert!(!batches[0].vertices.is_empty());
        assert!(
            batches[0]
                .vertices
                .iter()
                .all(|(p, _, _)| range.contains(&p[0]))
        );
        if fraction == 0.5 {
            assert!(batches.iter().skip(2).any(|b| !b.vertices.is_empty()))
        }
    }
}
/// DMap and NPC effects loop on a motion track but belong to no model, so they
/// are standalone effects and drawn at 100%. An NPC's `Effect=` goes into the
/// actor's `Game3DEffect` holder (actor+0x84c), not onto the NPC mesh.
pub(crate) fn full_size(
    (mut parts, mut particles): (Vec<Part>, Vec<ParticleEffect>),
) -> (Vec<Part>, Vec<ParticleEffect>) {
    for timing in parts
        .iter_mut()
        .filter_map(|p| p.effect.as_mut())
        .chain(particles.iter_mut().map(|p| &mut p.timing))
    {
        timing.projection_scale = 1.;
    }
    (parts, particles)
}
// Screen Y increases downward. C3 Phy_Prepare defaults to D3DCULL_CW.
pub(crate) fn front_facing([a, b, c]: [[f32; 3]; 3]) -> bool {
    (b[0] - a[0]) * (c[1] - a[1]) < (b[1] - a[1]) * (c[0] - a[0])
}

#[test]
fn projected_winding() {
    let [a, b, c] = [[0.; 3], [1., 0., 0.], [0., 1., 0.]];
    assert!(front_facing([a, c, b]));
    assert!(!front_facing([a, b, c]));
    assert!(!front_facing([a, b, b]));
}

fn project(p: Vector3, rotation: f32, scale: f32) -> [f32; 3] {
    let (rs, rc) = rotation.sin_cos();
    let p = Vector3 {
        x: p.x * rc - p.y * rs,
        y: p.x * rs + p.y * rc,
        z: p.z,
    };
    let (s, c) = (-std::f32::consts::FRAC_PI_4).sin_cos();
    [
        p.x * scale,
        (p.y * s + p.z * c) * scale,
        (p.y * c - p.z * s) * scale,
    ]
}
impl Model {
    pub fn textures(&self) -> impl Iterator<Item = &str> {
        self.parts
            .iter()
            .map(|p| p.texture.as_str())
            .chain(self.particles.iter().map(|p| p.texture.as_str()))
    }
    #[cfg(any(test, feature = "dev-checks"))]
    pub fn sample(&self, seconds: f32) -> Vec<Batch> {
        Self::sample_parts(&self.parts, &self.particles, seconds, true)
    }
    pub fn sample_with_rotation(&self, seconds: f32, rotation: f32) -> Vec<Batch> {
        Self::sample_oriented(&self.parts, &self.particles, seconds, true, rotation)
    }
    /// Standalone effect geometry has no actor skeleton, size or facing.
    pub fn sample_parts(
        parts: &[Part],
        particles: &[ParticleEffect],
        seconds: f32,
        looping: bool,
    ) -> Vec<Batch> {
        Self::sample_oriented(parts, particles, seconds, looping, 0.)
    }
    pub fn sample_oriented(
        parts: &[Part],
        particles: &[ParticleEffect],
        seconds: f32,
        looping: bool,
        rotation: f32,
    ) -> Vec<Batch> {
        let mut batches = Vec::new();
        for part in parts {
            if !looping && part.track == usize::MAX && seconds >= part.effect_duration() {
                continue;
            }
            let Some(motion) = &part.local else {
                continue;
            };
            let timing = part
                .effect
                .as_ref()
                .expect("Map effects have authored timing");
            let frame = crate::character::effect_frame(
                seconds,
                timing.interval_ms,
                motion.frame_count,
                looping,
            );
            let opacity = part.opacity_at_frame(frame);
            if opacity <= 0. {
                continue;
            }
            let palette: Vec<_> = (0..motion.bone_count)
                .map(|bone| {
                    part.mesh
                        .initial_matrix
                        .multiply(motion.matrix_at(bone, frame))
                })
                .collect();
            let offset = part.mesh.texture_offset_at(frame);
            let project_vertex = |index: u16| {
                let v = &part.mesh.vertices[index as usize];
                let matrix = (0..2)
                    .find(|i| v.bone_weights[*i] > 0.)
                    .and_then(|i| palette.get(v.bone_indices[i] as usize))
                    .unwrap_or(&part.mesh.initial_matrix);
                (
                    project(
                        matrix.transform_point(v.position),
                        rotation,
                        timing.projection_scale,
                    ),
                    [
                        v.texture_coordinate.x + offset.x,
                        v.texture_coordinate.y + offset.y,
                    ],
                    opacity,
                )
            };
            let vertices: Vec<ParticleVertex> =
                [&part.mesh.opaque_indices, &part.mesh.alpha_indices]
                    .into_iter()
                    .flat_map(|indices| indices.as_chunks::<3>().0)
                    .map(|triangle| triangle.map(project_vertex))
                    .filter(|triangle| {
                        !timing.cull_clockwise || front_facing(triangle.map(|v| v.0))
                    })
                    .flatten()
                    .collect();
            batches.push(Batch {
                texture: part.texture.clone(),
                vertices,
                blend: timing.blend,
                depth_write: false,
            });
        }
        for effect in particles {
            let index = (seconds * 1000. / effect.timing.interval_ms) as usize;
            if !looping && index >= effect.system.frames.len() {
                continue;
            }
            let index = index % effect.system.frames.len();
            let sample = &effect.system.frames[index];
            let rows = effect.system.rows.clamp(1, 256);
            let cell = 1. / rows as f32;
            let mut vertices = Vec::new();
            for particle in &sample.particles {
                let scale = effect.timing.projection_scale;
                let center = project(
                    sample.matrix.transform_point(particle.position),
                    rotation,
                    scale,
                );
                let radius = particle.size * scale;
                let tile = (particle.age.clamp(0., 1.) * (rows * rows - 1) as f32).floor() as u32;
                let (u, v) = ((tile % rows) as f32 * cell, (tile / rows) as f32 * cell);
                for (dx, dy, uv) in [
                    (-1., -1., [u, v]),
                    (1., -1., [u + cell, v]),
                    (1., 1., [u + cell, v + cell]),
                    (-1., -1., [u, v]),
                    (1., 1., [u + cell, v + cell]),
                    (-1., 1., [u, v + cell]),
                ] {
                    vertices.push((
                        [center[0] + dx * radius, center[1] + dy * radius, center[2]],
                        uv,
                        1.,
                    ));
                }
            }
            batches.push(Batch {
                texture: effect.texture.clone(),
                vertices,
                blend: effect.timing.blend,
                depth_write: false,
            });
        }
        batches
    }
    #[cfg(any(test, feature = "dev-checks"))]
    pub fn export(&self, assets: &mut Assets, directory: &std::path::Path) -> Result<()> {
        for i in 0..6 {
            let mut batches = self.sample(i as f32 * 0.164);
            for batch in &mut batches {
                for (p, _, _) in &mut batch.vertices {
                    p[0] += 128.;
                    p[1] += 150.;
                }
            }
            crate::paperdoll::render_batches(assets, batches, [256, 256])?
                .save(directory.join(format!("{}-{i}.png", self.name)))?;
        }
        Ok(())
    }
}
