use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
struct DamageFrame {
    x: f32,
    lift: f32,
    scale: f32,
    opacity: f32,
    echo: bool,
}

impl DamageFrame {
    // Conquer.exe 0x4be685 -> 0x4d47b6 -> 0x4d49cd. A miss is a real entry.
    fn interaction(sequence: u64, age_ms: u128) -> Option<Self> {
        Self::sample(sequence, age_ms.checked_sub(300)?, 30)
    }

    // Scene::visible_numbers already applied flight, volley and queue delays.
    fn spell(sequence: u64, age: f32, arrow: Option<u32>) -> Option<Self> {
        if !(0. ..=1.45).contains(&age) {
            return None;
        }
        let ms = (age * 1000.) as u128;
        match arrow {
            Some(index) => Self::sample(sequence.wrapping_add(u64::from(index)), ms, 30),
            None => Self::sample(sequence, ms, 10),
        }
    }

    fn sample(sequence: u64, ms: u128, spread: u64) -> Option<Self> {
        if ms > 1450 {
            return None;
        }
        // Use a repeatable offset in the native rand() % (2 * spread) - spread range.
        // Consecutive events are separated even when their timestamps match.
        let width = spread * 2;
        let x = ((sequence % width) * 37 % width) as f32 - spread as f32;
        let impact = (ms as f32 / 250.).min(1.);
        let drift = ((ms as f32 - 250.) / 1200.).max(0.);
        Some(Self {
            x,
            lift: 100. + 80. * drift,
            scale: 1. - 0.7 * impact,
            opacity: ((32. + 223. * impact) / 255.) * (1. - drift),
            echo: ms <= 250,
        })
    }
}

// CountB/Count.c3 maps the 64x64 sheet to X/Z with a static bone transform.
// 0x4d47b6 sets a 64-unit advance independent of each digit's transparent margins.
const COUNT_B_SCALE: [f32; 2] = [1.460352, 1.925509];

fn damage_quad(
    center: [f32; 2],
    size: [f32; 2],
    scale: f32,
    index: usize,
    count: usize,
) -> ([f32; 2], [f32; 2]) {
    let width = size[0] * COUNT_B_SCALE[0] * scale;
    let height = size[1] * COUNT_B_SCALE[1] * scale;
    let offset = (index as f32 - (count as f32 - 1.) * 0.5) * 64. * scale;
    (
        [center[0] + offset - width * 0.5, center[1] - height * 0.5],
        [width, height],
    )
}

#[test]
fn damage_uses_count_mesh_scale_and_fixed_pitch_for_different_widths() {
    let center = [120., 80.];
    let scale = DamageFrame::interaction(1, 550).unwrap().scale;
    let (left, narrow) = damage_quad(center, [20., 40.], scale, 0, 2);
    let (right, wide) = damage_quad(center, [32., 40.], scale, 1, 2);
    assert!((wide[1] - 23.106).abs() < 0.001);
    assert!((wide[0] - 14.019).abs() < 0.001);
    assert!((left[0] + narrow[0] * 0.5 - 110.4).abs() < 0.001);
    assert!((right[0] + wide[0] * 0.5 - 129.6).abs() < 0.001);
    assert!((left[1] + narrow[1] * 0.5 - center[1]).abs() < 0.001);
    assert_eq!(DamageFrame::spell(1, 0.85, None).unwrap().scale, scale);
}

#[test]
fn settled_pheasant_hit_preserves_four_digit_mesh_bounds() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    // run57, frame 2646939612. The blue outline spans 76 x 31 px. The quads
    // include faint edge pixels and the transparent margins of the DDS crops.
    let frame = DamageFrame::interaction(0, 850).unwrap();
    let text = "4650";
    let mut left = f32::INFINITY;
    let mut right = f32::NEG_INFINITY;
    let mut height = 0_f32;
    for (i, digit) in text.chars().enumerate() {
        let path = format!("c3/effect/CountB/CountB{digit}.dds");
        let glyph = prepare_counter_glyph(&assets.image(&path).unwrap(), None);
        let size = [glyph.width() as f32, glyph.height() as f32];
        let ([x, _], [w, h]) = damage_quad([0., 0.], size, frame.scale, i, text.len());
        left = left.min(x);
        right = right.max(x + w);
        height = height.max(h);
    }
    // Three 19.2 px advances plus half each of the 54 and 55 texel end crops.
    assert!((left + 40.629).abs() < 0.001, "{left}");
    assert!((right - 40.848).abs() < 0.001, "{right}");
    assert!((height - 36.970).abs() < 0.001, "{height}");
}

#[test]
fn damage_scale_matches_supplied_count_b_motion() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let bytes = assets.read("c3/effect/CountB/Count.c3").unwrap();
    let model = sandbox_data::c3::C3Document::parse(&bytes).unwrap();
    for key in &model.motions[0].keys {
        let matrix = key.bone_matrices[0].values;
        assert!((matrix[0] - COUNT_B_SCALE[0]).abs() < 0.00001);
        assert!((matrix[6] + COUNT_B_SCALE[1]).abs() < 0.00001);
    }
}

#[test]
fn spell_digits_use_the_narrow_spread_after_impact() {
    assert!(DamageFrame::spell(0, f32::NAN, None).is_none());
    assert!(DamageFrame::spell(0, -0.001, None).is_none());
    assert!(DamageFrame::spell(0, 1.451, None).is_none());
    for sequence in 0..20 {
        let start = DamageFrame::spell(sequence, 0., None).unwrap();
        assert!((-10.0..10.0).contains(&start.x));
        assert_eq!(start.scale, 1.);
        let drift = DamageFrame::spell(sequence, 0.85, None).unwrap();
        assert_eq!((drift.x, drift.lift, drift.opacity), (start.x, 140., 0.5));
    }
}

#[test]
fn rapid_digits_keep_independent_offsets_when_earlier_arrows_expire() {
    let x = |index, age| DamageFrame::spell(u64::MAX, age, Some(index)).unwrap().x;
    assert_ne!(x(0, 0.), x(1, 0.));
    assert_eq!(x(1, 0.), -30.);
    assert_eq!(x(1, 0.), x(1, 1.4));
}

#[test]
fn interaction_digits_wait_shrink_drift_and_expire() {
    let frame = |ms| DamageFrame::interaction(42, ms).unwrap();
    assert!(DamageFrame::interaction(42, 299).is_none());
    let start = frame(300);
    assert_eq!((start.scale, start.lift), (1., 100.));
    assert_eq!(start.opacity, 32. / 255.);
    let impact = frame(550);
    assert!(impact.echo);
    assert!((impact.scale - 0.3).abs() < 0.001);
    assert_eq!(impact.opacity, 1.);
    assert!(!frame(551).echo);
    assert_eq!((frame(1150).lift, frame(1150).opacity), (140., 0.5));
    assert_eq!(frame(1750).opacity, 0.);
    assert!(DamageFrame::interaction(42, 1751).is_none());
    assert!(DamageFrame::interaction(42, u128::MAX).is_none());
}

#[test]
fn simultaneous_hits_have_stable_independent_offsets() {
    for sequence in [0, 1, 59, 60, u64::MAX - 1] {
        let x = DamageFrame::interaction(sequence, 300).unwrap().x;
        assert!((-30.0..30.0).contains(&x));
        assert_eq!(x, DamageFrame::interaction(sequence, 1600).unwrap().x);
        assert_ne!(x, DamageFrame::interaction(sequence + 1, 300).unwrap().x);
    }
}

impl Renderer {
    pub(super) fn draw_combat(
        &mut self,
        assets: &mut Assets,
        scene: Scene<'_>,
        objects: &mut Vec<WorldObject>,
        overlays: &mut Vec<Draw>,
    ) -> Result<()> {
        let viewport = self.logical();
        let camera = self.camera(scene.map, scene.player.position);
        let mut labels = HashSet::new();
        let mut numbers = Vec::new();
        let mut spells = Vec::new();
        let now = std::time::Instant::now();
        for (sequence, received, event) in scene.npcs.actors.events.iter().rev() {
            let elapsed = now.saturating_duration_since(*received);
            match event {
                sandbox_net::combat::Event::Interaction(p) if matches!(p.kind, 2 | 25) => {
                    let delay = if p.kind == 25 {
                        let actors = &scene.npcs.actors;
                        let delay = actors.arrow_delay((*sequence, *received), p.target);
                        if actors.returned_after(p.target, *received, delay) {
                            continue;
                        }
                        std::time::Duration::from_secs_f32(delay)
                    } else {
                        std::time::Duration::ZERO
                    };
                    if let Some(age) = elapsed.checked_sub(delay)
                        && let Some(frame) = DamageFrame::interaction(*sequence, age.as_millis())
                    {
                        numbers.push((p.target, p.value, frame));
                    }
                }
                sandbox_net::combat::Event::Spell(p) => {
                    scene.npcs.actors.visible_numbers(
                        (*sequence, *received),
                        p,
                        elapsed.as_secs_f32(),
                        &mut spells,
                    );
                    for (target, value, age, arrow) in spells.drain(..) {
                        if let Some(frame) = DamageFrame::spell(*sequence, age, arrow) {
                            numbers.push((target, value, frame));
                        }
                    }
                }
                _ => {}
            }
        }
        let visuals: Vec<_> = scene
            .npcs
            .actors
            .visuals()
            .into_iter()
            .chain(scene.npcs.actors.soul_visuals())
            .collect();
        for (visual_index, visual) in visuals.into_iter().enumerate() {
            if visual.xp_fire.is_some() {
                continue;
            }
            let actor_id = visual.actor;
            let elapsed = visual.started.elapsed().as_secs_f32() - visual.delay;
            let (position, height) = if let Some(position) = visual.fixed_position {
                (position, 0.)
            } else if actor_id == scene.npcs.local_identity {
                (scene.player.position, scene.player.height)
            } else if let Some(n) = scene
                .npcs
                .records
                .get(&actor_id)
                .filter(|n| n.siege_health().is_some())
            {
                (n.combat_aim().map(f32::from), 0.)
            } else {
                let Some(actor) = scene.npcs.actors.records.get(&actor_id) else {
                    continue;
                };
                let Some(model) = scene.npcs.actors.model(actor) else {
                    continue;
                };
                let pose =
                    scene
                        .npcs
                        .actors
                        .pose(actor, model, std::time::Instant::now(), scene.map);
                (pose.position, pose.height)
            };
            let point = scene.map.project(position);
            let ground = [
                point[0] - camera[0] + visual.offset[0],
                point[1] - camera[1] - height + visual.offset[1],
            ];
            if !visual.visible {
                continue;
            }
            let Some(effect) = scene.npcs.actors.effects.get(&visual.name) else {
                continue;
            };
            let seconds = elapsed - effect.delay;
            if seconds < 0. || !visual.looping && seconds >= effect.duration {
                continue;
            }
            let depth_group = if visual.fixed_position.is_some() {
                (1u64 << 48) | visual_index as u64
            } else if actor_id == scene.npcs.local_identity {
                0
            } else {
                u64::from(actor_id)
            };
            let batches = crate::world_effects::Model::sample_oriented(
                &effect.parts,
                &effect.particles,
                seconds,
                visual.looping,
                visual.rotation,
            );
            let mut visual_draws = Vec::with_capacity(batches.len() + 1);
            if visual.trail.len() >= 2
                && let Some(trail_texture) = &visual.trail_texture
                && let Some(texture) = self.texture(assets, trail_texture)
            {
                let base_origin = [point[0] - camera[0], point[1] - camera[1] - height];
                let vertices = push_trail_ribbon_vertices(
                    &mut self.scratch.arena,
                    &visual.trail,
                    base_origin,
                    viewport,
                    5.2,
                );
                if !vertices.is_empty() {
                    visual_draws.push(Draw {
                        texture,
                        vertices,
                        depth_test: true,
                        depth_write: false,
                        depth_group,
                        scissor: None,
                        blend: Blend::Alpha,
                    });
                }
            }

            for batch in batches {
                if let Some(texture) = self.texture(assets, &batch.texture) {
                    let vertices =
                        self.push_vertices(batch.vertices.into_iter().map(|(p, uv, opacity)| {
                            Vertex {
                                brightness: 1.0,
                                position: clip(
                                    [
                                        ground[0] + p[0] * visual.scale,
                                        ground[1] + p[1] * visual.scale,
                                    ],
                                    (0.5 + p[2] * 0.0005).clamp(0.001, 0.999),
                                    viewport,
                                ),
                                uv,
                                opacity,
                            }
                        }));
                    visual_draws.push(Draw {
                        texture,
                        vertices,
                        depth_test: true,
                        depth_write: false,
                        depth_group,
                        scissor: None,
                        blend: batch.blend,
                    });
                }
            }
            if !visual_draws.is_empty() {
                objects.push(WorldObject {
                    tile: position,
                    base: [1.0, 1.0],
                    scene_part: false,
                    draws: visual_draws,
                    children: Vec::new(),
                });
            }
        }
        let mut remaining = sandbox_net::combat::SpellEffect::MAX_TARGETS;
        for (target, value, frame) in numbers {
            if remaining == 0 {
                break;
            }
            let position = if target == scene.npcs.local_identity {
                scene.player.position
            } else if let Some(n) = scene
                .npcs
                .records
                .get(&target)
                .filter(|n| n.siege_health().is_some())
            {
                n.combat_aim().map(f32::from)
            } else {
                let Some(actor) = scene.npcs.actors.records.get(&target) else {
                    continue;
                };
                actor.position.map(f32::from)
            };
            remaining -= 1;
            let point = scene.map.project(position);
            let tint = (target == scene.npcs.local_identity).then_some((2_u8, [255, 255, 0]));
            let center = point[0] - camera[0] + frame.x;
            let y = point[1] - camera[1] - frame.lift;
            let text = value.to_string();
            if let Some(items) = text
                .chars()
                .map(|digit| self.counter_glyph(assets, false, digit, tint))
                .collect::<Option<Vec<_>>>()
            {
                let layers = [(1., y, frame.opacity), (1.3, y - 6.4, frame.opacity * 0.3)];
                for (scale, top, fade) in layers.into_iter().take(if frame.echo { 2 } else { 1 }) {
                    for (index, &(texture, size)) in items.iter().enumerate() {
                        let (origin, size) = damage_quad(
                            [center, top],
                            size,
                            frame.scale * scale,
                            index,
                            items.len(),
                        );
                        let vertices =
                            self.push_quad_with(origin, size, viewport, |v| v.opacity = fade);
                        overlays.push(Draw {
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
                continue;
            }
            let name = format!("@damage/{value}");
            if labels.insert(name.clone()) && !self.labels.combat.contains(&name) {
                let mut label = image::RgbaImage::new(
                    (128. * self.scale).round() as u32,
                    (32. * self.scale).round() as u32,
                );
                crate::labels::write_sized(
                    &mut label,
                    crate::labels::font()?.as_ref(),
                    &text,
                    [2. * self.scale, 2. * self.scale],
                    20. * self.scale,
                    [255, 255, 255],
                );
                self.upload(&name, label);
            }
            if let Some(texture) = self.textures.id(&name) {
                let vertices =
                    self.push_quad_with([center - 16., y + 8.], [128., 32.], viewport, |v| {
                        v.opacity = frame.opacity
                    });
                overlays.push(Draw {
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
        for name in self.labels.combat.difference(&labels) {
            self.textures.remove(name);
        }
        self.labels.combat = labels;
        Ok(())
    }
}
