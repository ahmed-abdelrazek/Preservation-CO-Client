//! Native SHAP ribbon endpoints and SMOT frame matrices (C3_CORE Shape_Load).
use super::*;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct C3Shape {
    pub name: String,
    pub polygons: Vec<Vec<Vector3>>,
    pub texture: String,
    pub segments: u32,
    pub matrices: Vec<Matrix4>,
}

impl C3Shape {
    pub(super) fn parse(bytes: &[u8]) -> Result<Self, ContentError> {
        let mut r = SliceReader::new("C3 SHAP", bytes);
        let name = read_sized_string(&mut r)?;
        let count = r.read_u32_le()?;
        if count == 0 || count > 256 {
            return Err(invalid("Invalid shape polygon count"));
        }
        let mut polygons = Vec::new();
        for _ in 0..count {
            let n = r.read_u32_le()?;
            if !(2..=256).contains(&n) {
                return Err(invalid("Invalid shape point count"));
            }
            let points = (0..n)
                .map(|_| read_vector3(&mut r))
                .collect::<Result<Vec<_>, _>>()?;
            if points
                .iter()
                .any(|p| ![p.x, p.y, p.z].iter().all(|n| n.is_finite()))
            {
                return Err(invalid("Nonfinite shape point"));
            }
            polygons.push(points);
        }
        let texture = read_sized_string(&mut r)?;
        let segments = r.read_u32_le()?;
        if !(1..=256).contains(&segments) || r.remaining() != 0 {
            return Err(invalid("Unsupported shape segment count/trailer"));
        }
        Ok(Self {
            name,
            polygons,
            texture,
            segments,
            matrices: Vec::new(),
        })
    }
    pub(super) fn motion(&mut self, bytes: &[u8]) -> Result<(), ContentError> {
        let mut r = SliceReader::new("C3 SMOT", bytes);
        let frames = r.read_u32_le()?;
        if frames == 0
            || frames > 4096
            || frames as usize * 64 != r.remaining()
            || u64::from(frames) * u64::from(self.segments + 1) > 262144
        {
            return Err(invalid("Invalid shape motion size"));
        }
        self.matrices = (0..frames)
            .map(|_| read_matrix(&mut r))
            .collect::<Result<Vec<_>, _>>()?;
        if self
            .matrices
            .iter()
            .flat_map(|m| m.values)
            .any(|n| !n.is_finite())
        {
            return Err(invalid("Nonfinite shape motion"));
        }
        Ok(())
    }
    /// Reconstruct elapsed authored endpoint history, independent of redraw rate.
    pub fn ribbon(&self) -> Result<(C3Mesh, C3Motion), ContentError> {
        if self.matrices.is_empty() {
            return Err(invalid("Shape has no SMOT"));
        }
        let edges = self.segments + 1;
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        for edge in 0..edges {
            for side in 0..2 {
                vertices.push(C3Vertex {
                    position: self.polygons[0][side],
                    texture_coordinate: Vector2 {
                        x: 0.95 * (1. - edge as f32 / self.segments as f32),
                        y: side as f32,
                    },
                    colour: u32::MAX,
                    bone_indices: [edge, edge],
                    bone_weights: [1., 0.],
                });
            }
            if edge > 0 {
                let i = (edge * 2) as u16;
                indices.extend([i - 2, i - 1, i, i, i - 1, i + 1]);
            }
        }
        let keys = (0..self.matrices.len())
            .map(|frame| MotionKey {
                frame: frame as u32,
                bone_matrices: (0..edges as usize)
                    .map(|age| self.matrices[frame.saturating_sub(age)])
                    .collect(),
            })
            .collect();
        let mesh = C3Mesh {
            name: self.name.clone(),
            blend_count: 1,
            opaque_vertex_count: 0,
            alpha_vertex_count: vertices.len() as u32,
            vertices,
            opaque_indices: Vec::new(),
            alpha_indices: indices,
            texture_name: self.texture.clone(),
            bounds_minimum: Vector3::default(),
            bounds_maximum: Vector3::default(),
            initial_matrix: Matrix4::IDENTITY,
            texture_rows: 1,
            transparency_keys: Vec::new(),
            draw_keys: Vec::new(),
            texture_keys: Vec::new(),
            extension_tag: None,
        };
        Ok((
            mesh,
            C3Motion {
                bone_count: edges,
                frame_count: self.matrices.len() as u32,
                keys,
                morph_count: 0,
                morph_values: Vec::new(),
            },
        ))
    }
}

#[cfg(test)]
#[path = "../tests/c3_shape.rs"]
mod tests;
