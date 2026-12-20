use super::*;
/// Explicit headless regression through the same reaction/mesh path as the GPU.
#[cfg(any(test, feature = "dev-checks"))]
pub fn export_pickup(
    assets: &mut Assets,
    character: &Character,
    output: &Path,
) -> crate::assets::Result<()> {
    let started = Instant::now();
    let position = [444, 453];
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    scene.events.push((
        1,
        started,
        sandbox_net::combat::Event::PickupStarted {
            actor: 42,
            position,
        },
    ));
    let duration = character.duration(Action::Pickup);
    let mut strip = image::RgbaImage::from_pixel(256 * 5, 384, image::Rgba([48, 56, 64, 255]));
    let mut samples = Vec::new();
    for (index, fraction) in [0., 0.25, 0.5, 0.75, 1.05].into_iter().enumerate() {
        let now = started + duration.mul_f32(fraction);
        if index == 2 || index == 4 {
            // Incoming self echoes, including one after the clip, never restart it.
            scene.events.push((
                index as u64 + 1,
                now,
                sandbox_net::combat::Event::Pickup {
                    actor: 42,
                    position,
                },
            ));
        }
        let reaction = scene.reaction(42, position.map(f32::from), character, now);
        if (fraction < 1.) != reaction.is_some()
            || reaction.is_some_and(|(a, _)| a != Action::Pickup)
        {
            return Err("Local pickup presentation requires no incoming animation echo and must finish once".into());
        }
        let (action, progress) = reaction.map_or((Action::Idle, Some(0.)), |(a, p)| (a, Some(p)));
        let batches = character
            .parts
            .iter()
            .filter(|part| part.effect.is_none())
            .map(|part| {
                let points = character.vertices(part, 0., action, 0., progress);
                crate::paperdoll::Batch {
                    texture: part.texture.clone(),
                    blend: crate::weapon_effects::Blend::Alpha,
                    depth_write: true,
                    vertices: part
                        .mesh
                        .opaque_indices
                        .iter()
                        .chain(&part.mesh.alpha_indices)
                        .map(|i| {
                            let (p, uv) = points[*i as usize];
                            ([128. + p[0], 300. + p[1], p[2]], uv, 1.)
                        })
                        .collect(),
                }
            })
            .collect();
        let image = crate::paperdoll::render_batches(assets, batches, [256, 384])?;
        image::imageops::overlay(&mut strip, &image, index as i64 * 256, 0);
        samples.push(serde_json::json!({"fraction":fraction,"action":action.catalog_id(),"progress":progress}));
    }
    strip.save(output.join("synthetic-local-pickup-sequence.png"))?;
    std::fs::write(
        output.join("pickup-animation.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"synthetic":true,"socketsOpened":false,"incomingEchoRequired":false,"clipMilliseconds":duration.as_millis(),"samples":samples}),
        )?,
    )?;
    Ok(())
}
pub fn check_assets(assets: &mut Assets, probe: &Path, output: &Path) -> crate::assets::Result<()> {
    if std::fs::metadata(probe)?.len() > 16 * 1024 * 1024 {
        return Err("Actor probe exceeds limit".into());
    }
    let input: serde_json::Value = serde_json::from_slice(&std::fs::read(probe)?)?;
    let records = input["actors"]
        .as_array()
        .filter(|v| v.len() <= 512)
        .ok_or("Missing bounded native actor records")?;
    std::fs::create_dir(output)?;
    let mut checked = HashSet::new();
    let mut results = Vec::new();
    let mut failed = false;
    for record in records {
        let hex = record["rawHex"]
            .as_str()
            .ok_or("Missing actor packet bytes")?;
        if hex.len() > 2048 || !hex.len().is_multiple_of(2) {
            return Err("Invalid actor hex length".into());
        }
        let bytes = hex
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| {
                let text = std::str::from_utf8(c)?;
                Ok(u8::from_str_radix(text, 16)?)
            })
            .collect::<crate::assets::Result<Vec<_>>>()?;
        let spawn = sandbox_net::actors::Spawn::decode(&bytes)?;
        let actor = Actor::new(spawn, Instant::now());
        if !checked.insert(key(&actor)) {
            continue;
        }
        let result = (|| -> crate::assets::Result<_> {
            let model = Character::load_actor(assets, &actor.spawn)?;
            let sound = crate::audio::Prepared::load(assets, &model)?.report();
            let mut textures = 0;
            for path in model.textures() {
                assets.image(path)?;
                textures += 1;
            }
            for action in Action::ALL {
                for part in &model.parts {
                    for p in [0., 0.5, 1.] {
                        let vertices = model.vertices(part, 0., action, 0., Some(p));
                        if vertices.is_empty()
                            || vertices
                                .iter()
                                .any(|(p, uv)| p.iter().chain(uv).any(|v| !v.is_finite()))
                        {
                            return Err("Invalid actor pose".into());
                        }
                    }
                }
            }
            let directory = output.join(format!("actor-{}", actor.spawn.identity));
            std::fs::create_dir(&directory)?;
            crate::paperdoll::export(assets, &model, &directory)?;
            Ok(
                serde_json::json!({"name":actor.spawn.name(),"identity":actor.spawn.identity,"lookface":actor.spawn.lookface,"body":model.body_id,"scale":model.display_scale,"textures":textures,"actions":Action::ALL.len(),"audio":sound,"groundZRange":model.parts.first().map(|part|{
                    let points=model.vertices(part,0.,Action::Idle,0.,Some(0.));
                    points.iter().map(|(p,_)|(p[1]+p[2])*std::f32::consts::FRAC_1_SQRT_2/(0.75*model.display_scale)).fold([f32::INFINITY,f32::NEG_INFINITY],|b,z|[b[0].min(z),b[1].max(z)])
                })}),
            )
        })();
        match result {
            Ok(report) => results.push(report),
            Err(error) => {
                failed = true;
                results.push(serde_json::json!({"name":actor.spawn.name(),"identity":actor.spawn.identity,"error":error.to_string()}));
            }
        }
    }
    std::fs::write(
        output.join("actors.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"renderedAppearances":results,"visualParityVerified":false,"socketsOpened":false}),
        )?,
    )?;
    let catalog = crate::weapon_effects::Catalog::load(assets)?;
    let textures = sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3dtexture.ini")?);
    let mut effects = Vec::new();
    for name in [
        "goldendragon",
        "dragonhate",
        "reddragon",
        "phoenix",
        "fastflash",
        "rainbow",
        "goldenkylin",
        "purpleray",
        "moon",
        "recovery",
        "Aegis4",
        "zf2-e250",
        "zf2-e001",
        "SuperXp-3",
        "Tornado",
        "SuperSoldier",
        "Thunder",
        "flysword6",
        "ballblast1",
        crate::xp_timer::FIRE_EFFECT,
    ] {
        let check = (|| -> crate::assets::Result<_> {
            let effect =
                crate::character::CoolEffect::load(assets, &catalog, &textures, name.into())?;
            for part in &effect.parts {
                assets.image(&part.texture)?;
            }
            // Sampled geometry extent at half duration, to place screen-anchored effects.
            let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
            for (frame, seconds) in [0., effect.duration * 0.5, (effect.duration - 0.001).max(0.)]
                .into_iter()
                .enumerate()
            {
                let mut batches = crate::world_effects::Model::sample_parts(
                    &effect.parts,
                    &effect.particles,
                    seconds,
                    false,
                );
                if batches
                    .iter()
                    .flat_map(|b| &b.vertices)
                    .any(|(p, uv, opacity)| {
                        p.iter()
                            .chain(uv)
                            .chain(std::iter::once(opacity))
                            .any(|v| !v.is_finite())
                    })
                {
                    return Err("Invalid standalone effect geometry".into());
                }
                if frame == 1 {
                    for (p, _, _) in batches.iter().flat_map(|b| &b.vertices) {
                        bounds = [
                            bounds[0].min(p[0]),
                            bounds[1].min(p[1]),
                            bounds[2].max(p[0]),
                            bounds[3].max(p[1]),
                        ];
                    }
                }
                for batch in &mut batches {
                    for (p, _, _) in &mut batch.vertices {
                        p[0] += 256.;
                        p[1] += 300.;
                    }
                }
                crate::paperdoll::render_batches(assets, batches, [512, 512])?
                    .save(output.join(format!("effect-{name}-{frame}.png")))?;
            }
            for p in &effect.particles {
                assets.image(&p.texture)?;
            }
            Ok(
                serde_json::json!({"name":name,"meshes":effect.parts.len(),"particles":effect.particles.len(),"seconds":effect.duration,"boundsAtHalfDuration":bounds}),
            )
        })();
        match check {
            Ok(value) => effects.push(value),
            Err(error) => {
                if ["goldendragon", "zf2-e250", "zf2-e001", "SuperXp-3"].contains(&name) {
                    failed = true;
                }
                effects.push(serde_json::json!({"name":name,"error":error.to_string()}));
            }
        }
    }
    // The screen-anchored active-XP indicator at three points of its window (1024x768).
    if let Ok(effect) = crate::character::CoolEffect::load(
        assets,
        &catalog,
        &textures,
        crate::xp_timer::FIRE_EFFECT.into(),
    ) {
        for remaining in [20_000_u32, 10_000, 1_000] {
            let Some(anchor) = crate::xp_timer::fire_position(remaining, [1024, 768]) else {
                continue;
            };
            let mut batches = crate::world_effects::Model::sample_parts(
                &effect.parts,
                &effect.particles,
                effect.duration * 0.5,
                true,
            );
            for batch in &mut batches {
                for (p, _, _) in &mut batch.vertices {
                    p[0] += anchor[0] + effect.offset[0];
                    p[1] += anchor[1] + effect.offset[1];
                }
            }
            crate::paperdoll::render_batches(assets, batches, [1024, 768])?
                .save(output.join(format!("xp-fire-{remaining}.png")))?;
        }
    }
    std::fs::write(
        output.join("combat-effects.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"effects":effects,"visualParityVerified":false,"socketsOpened":false}),
        )?,
    )?;
    if failed {
        return Err("Actor asset coverage has failures; inspect actors.json".into());
    }
    Ok(())
}
