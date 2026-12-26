use super::*;
impl Character {
    // GameRole 0x10003500 binds arrows to v_r_weapon but only draws them
    // in these attack poses. Keep the off-hand binding for the next draw.
    pub(crate) fn track_visible(&self, track: usize, action: Action) -> bool {
        matches!(action.catalog_id(), 401..=404 | 520 | 620)
            || !self.weapons.iter().any(|weapon| {
                weapon.track == track
                    && weapon.slot == sandbox_data::weapon_action::WeaponSlot::Off
                    && weapon.item / 10_000 == 105
            })
    }

    pub fn textures(&self) -> impl Iterator<Item = &str> {
        self.parts
            .iter()
            .map(|p| p.texture.as_str())
            .chain(self.particles.iter().map(|p| p.texture.as_str()))
            .chain(self.flashes.iter().flat_map(|f| {
                f.effect.iter().flat_map(|e| {
                    e.ribbons
                        .iter()
                        .chain(&e.meshes)
                        .map(|p| p.texture.as_str())
                })
            }))
            .chain(self.cool.iter().chain(self.cool_full.iter()).flat_map(|c| {
                c.parts
                    .iter()
                    .map(|p| p.texture.as_str())
                    .chain(c.particles.iter().map(|p| p.texture.as_str()))
            }))
    }
    pub fn cool_sample(
        &self,
        action: Action,
        elapsed: Option<f32>,
        echo: Option<sandbox_net::movement::CoolEcho>,
    ) -> Option<(&CoolEffect, f32)> {
        let (effect, elapsed) = if self.server_owned {
            let echo = echo?;
            let family = |p: u16| match p / 10 {
                1 => Some(1),
                2 => Some(2),
                4 => Some(4),
                10..=15 => Some(10),
                _ => None,
            };
            if family(u16::from(echo.profession)).is_none()
                || family(u16::from(echo.profession)) != family(self.profession?)
            {
                return None;
            }
            (
                if echo.full_set {
                    self.cool_full.as_ref()?
                } else {
                    self.cool.as_ref()?
                },
                Some(echo.started.elapsed().as_secs_f32()),
            )
        } else {
            (self.cool.as_ref()?, elapsed)
        };
        effect.sample(action, elapsed).map(|t| (effect, t))
    }
    pub fn profession_name(&self) -> &'static str {
        match self.profession {
            Some(10) => "Trojan",
            Some(20) => "Warrior",
            Some(40) => "Archer",
            Some(100) => "Taoist",
            _ => "Scene profile",
        }
    }
    pub fn step_durations(&self) -> [std::time::Duration; 4] {
        self.step_timings().map(|t| t.duration(0))
    }
    pub fn step_timings(&self) -> [sandbox_net::movement::StepTiming; 4] {
        [
            Action::WalkLeft,
            Action::WalkRight,
            Action::RunLeft,
            Action::RunRight,
        ]
        .map(|action| self.step_timing(action))
    }
    pub fn step_timing(&self, action: Action) -> sandbox_net::movement::StepTiming {
        let index = action.index();
        sandbox_net::movement::StepTiming::from_frames(
            self.actions[index].motions[self.parts[0].track]
                .frame_count
                .max(1),
            self.intervals[index] as u64,
        )
    }
    pub fn jump_clip(&self) -> crate::motion_math::JumpClip {
        let index = Action::Jump.index();
        crate::motion_math::JumpClip {
            frames: self.actions[index].motions[self.parts[0].track]
                .frame_count
                .max(1),
            interval_ms: self.intervals[index] as u32,
        }
    }
    pub fn duration(&self, action: Action) -> std::time::Duration {
        let action = action.index();
        std::time::Duration::from_secs_f32(
            self.actions[action].motions[self.parts[0].track]
                .frame_count
                .max(1) as f32
                * self.intervals[action]
                / 1000.0,
        )
    }
    pub fn particle_vertices(
        &self,
        effect: &crate::weapon_effects::ParticleEffect,
        seconds: f32,
        action: Action,
        facing: f32,
        progress: Option<f32>,
    ) -> Vec<ParticleVertex> {
        // Cool emitters are rooted in the scene like the remote role effect.
        // Only emitters bound to a weapon follow the character's turn.
        let facing = if effect.track == usize::MAX {
            0.
        } else {
            facing
        };
        self.particles_in_view(
            effect,
            seconds,
            action,
            (facing, progress, -std::f32::consts::FRAC_PI_4),
        )
    }
    pub fn portrait_particles(
        &self,
        effect: &crate::weapon_effects::ParticleEffect,
        seconds: f32,
    ) -> Vec<ParticleVertex> {
        self.particles_in_view(
            effect,
            seconds,
            Action::Idle,
            (0.0, None, -15.0_f32.to_radians()),
        )
    }
    pub(super) fn particles_in_view(
        &self,
        effect: &crate::weapon_effects::ParticleEffect,
        seconds: f32,
        action: Action,
        view: (f32, Option<f32>, f32),
    ) -> Vec<ParticleVertex> {
        if !self.track_visible(effect.track, action) {
            return Vec::new();
        }
        let (facing, progress, tilt) = view;
        let action = action.index();
        let track = &self.actions[action].motions[if effect.track == usize::MAX {
            0
        } else {
            effect.track
        }];
        let frame = progress.map_or_else(
            || {
                (seconds * 1000.0 / self.intervals[action])
                    .rem_euclid(track.frame_count.max(1) as f32)
            },
            |p| step_frame(p, track.frame_count),
        );
        let index =
            (seconds * 1000.0 / effect.timing.interval_ms) as usize % effect.system.frames.len();
        let sample = &effect.system.frames[index];
        if effect.track == usize::MAX
            && seconds * 1000. / effect.timing.interval_ms >= effect.system.frames.len() as f32
        {
            return Vec::new();
        }
        let matrix = if effect.track == usize::MAX {
            sample.matrix
        } else {
            sample.matrix.multiply(track.matrix_at(0, frame))
        };
        let (s, c) = facing.sin_cos();
        let (ts, tc) = tilt.sin_cos();
        let rows = effect.system.rows;
        let scale = effect.timing.projection_scale;
        let cell = 1.0 / rows as f32;
        let mut result = Vec::with_capacity(sample.particles.len() * 6);
        for particle in &sample.particles {
            let p = matrix.transform_point(particle.position);
            let x = p.x * c - p.y * s;
            let y = p.x * s + p.y * c;
            let center = [
                x * scale,
                (y * ts + p.z * tc) * scale,
                (y * tc - p.z * ts) * scale,
            ];
            let radius = particle.size * scale;
            let tile = (particle.age.clamp(0.0, 1.0) * (rows * rows - 1) as f32).floor() as u32;
            let u = (tile % rows) as f32 * cell;
            let v = (tile / rows) as f32 * cell;
            for (dx, dy, uv) in [
                (-1.0, -1.0, [u, v]),
                (1.0, -1.0, [u + cell, v]),
                (1.0, 1.0, [u + cell, v + cell]),
                (-1.0, -1.0, [u, v]),
                (1.0, 1.0, [u + cell, v + cell]),
                (-1.0, 1.0, [u, v + cell]),
            ] {
                result.push((
                    [center[0] + dx * radius, center[1] + dy * radius, center[2]],
                    uv,
                    1.0,
                ));
            }
        }
        result
    }
    pub fn vertices(
        &self,
        part: &Part,
        seconds: f32,
        action: Action,
        facing: f32,
        progress: Option<f32>,
    ) -> Vec<([f32; 3], [f32; 2])> {
        // Keep the Cool mesh and its particles in the same world orientation.
        let facing = if part.track == usize::MAX { 0. } else { facing };
        self.vertices_in_view(
            part,
            seconds,
            action,
            (facing, progress, -std::f32::consts::FRAC_PI_4),
        )
    }
    pub fn portrait_vertices(&self, part: &Part, seconds: f32) -> Vec<([f32; 3], [f32; 2])> {
        self.vertices_in_view(
            part,
            seconds,
            Action::Idle,
            (0.0, None, -15.0_f32.to_radians()),
        )
    }
    pub(super) fn vertices_in_view(
        &self,
        part: &Part,
        seconds: f32,
        action: Action,
        view: (f32, Option<f32>, f32),
    ) -> Vec<([f32; 3], [f32; 2])> {
        let (facing, progress, tilt) = view;
        let action = action.index();
        let track = &self.actions[action].motions[if part.track == usize::MAX {
            0
        } else {
            part.track
        }];
        let frame = progress.map_or_else(
            || (seconds * 1000.0 / self.intervals[action]) % track.frame_count.max(1) as f32,
            |p| step_frame(p, track.frame_count),
        );
        let motion = part.local.as_ref().unwrap_or(track);
        let attachment = if part.local.is_some() && part.track != usize::MAX {
            track.matrix_at(0, frame)
        } else {
            Matrix4::IDENTITY
        };
        let local_frame = part.effect.as_ref().map_or(frame, |effect| {
            super::effect_frame(
                seconds,
                effect.interval_ms,
                motion.frame_count,
                part.track != usize::MAX,
            )
        });
        let palette: Vec<Matrix4> = (0..motion.bone_count)
            .map(|b| {
                part.mesh
                    .initial_matrix
                    .multiply(motion.matrix_at(b, local_frame))
                    .multiply(attachment)
            })
            .collect();
        let (s, c) = facing.sin_cos();
        let (ts, tc) = tilt.sin_cos();
        let fallback = part.mesh.initial_matrix.multiply(attachment);
        let scale = part
            .effect
            .as_ref()
            .map_or(0.75, |effect| effect.projection_scale);
        let texture_offset = if part.effect.is_some() {
            part.mesh.texture_offset_at(local_frame)
        } else {
            Default::default()
        };
        part.mesh
            .vertices
            .iter()
            .map(|v| {
                let transform = (0..2)
                    .find(|i| v.bone_weights[*i] > 0.0)
                    .and_then(|i| palette.get(v.bone_indices[i] as usize))
                    .unwrap_or(&fallback);
                let p = transform.transform_point(v.position);
                let rotated = Vector3 {
                    x: p.x * c - p.y * s,
                    y: p.x * s + p.y * c,
                    z: p.z,
                };
                (
                    [
                        rotated.x * scale * self.display_scale,
                        (rotated.y * ts + rotated.z * tc) * scale * self.display_scale,
                        (rotated.y * tc - rotated.z * ts) * scale * self.display_scale,
                    ],
                    [
                        v.texture_coordinate.x + texture_offset.x,
                        v.texture_coordinate.y + texture_offset.y,
                    ],
                )
            })
            .collect()
    }
}
