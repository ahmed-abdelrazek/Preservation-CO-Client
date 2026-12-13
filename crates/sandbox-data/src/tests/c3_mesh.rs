use super::*;
use crate::c3::{C3Motion, MotionKey};
#[test]
fn authored_firephoenix_uv_cell_is_translated_without_being_shrunk_again() {
    assert_eq!(atlas_offset(4, 1), Vector2 { x: 0., y: 0. });
    assert_eq!(atlas_offset(4, 5), Vector2 { x: 0., y: 0.25 });
    let offset = atlas_offset(4, 16);
    assert_eq!([offset.x, offset.y], [0.75, 0.75]);
    assert_eq!([0.25 + offset.x, 0.25 + offset.y], [1., 1.]);
    assert_eq!(atlas_offset(1, 16), Vector2::default());
}

#[test]
fn transformed_vertex_keeps_the_stock_first_positive_influence_rule() {
    let vertex = C3Vertex {
        position: Vector3::default(),
        texture_coordinate: Vector2::default(),
        colour: 0,
        bone_indices: [0, 1],
        bone_weights: [0.25, 0.75],
    };
    let mesh = C3Mesh {
        name: "test".to_owned(),
        blend_count: 0,
        opaque_vertex_count: 1,
        alpha_vertex_count: 0,
        vertices: vec![vertex],
        opaque_indices: Vec::new(),
        alpha_indices: Vec::new(),
        texture_name: String::new(),
        bounds_minimum: Vector3::default(),
        bounds_maximum: Vector3::default(),
        initial_matrix: Matrix4::IDENTITY,
        texture_rows: 1,
        transparency_keys: Vec::new(),
        draw_keys: Vec::new(),
        texture_keys: Vec::new(),
        extension_tag: None,
    };
    let mut first = Matrix4::IDENTITY;
    first.values[12] = 4.0;
    let mut second = Matrix4::IDENTITY;
    second.values[12] = 40.0;
    let motion = C3Motion {
        bone_count: 2,
        frame_count: 1,
        keys: vec![MotionKey {
            frame: 0,
            bone_matrices: vec![first, second],
        }],
        morph_count: 0,
        morph_values: Vec::new(),
    };

    let result =
        mesh.transformed_vertex_position(&mesh.vertices[0], &motion, Matrix4::IDENTITY, 0.0);
    assert_eq!(result.x, 4.0);
}

fn mesh_bytes(index: u16) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0_u32.to_le_bytes()); // name length
    bytes.extend_from_slice(&0_u32.to_le_bytes()); // blend count
    bytes.extend_from_slice(&1_u32.to_le_bytes()); // opaque vertices
    bytes.extend_from_slice(&0_u32.to_le_bytes()); // alpha vertices
    bytes.extend_from_slice(&[0; 40]); // one vertex
    bytes.extend_from_slice(&1_u32.to_le_bytes()); // opaque triangles
    bytes.extend_from_slice(&0_u32.to_le_bytes()); // alpha triangles
    for _ in 0..3 {
        bytes.extend_from_slice(&index.to_le_bytes());
    }
    bytes.extend_from_slice(&0_u32.to_le_bytes()); // texture name length
    bytes.extend_from_slice(&[0; 24]); // bounds
    for value in Matrix4::IDENTITY.values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

#[test]
fn every_truncated_mesh_prefix_is_rejected() {
    let bytes = mesh_bytes(0);
    assert!(C3Mesh::parse(*b"PHY2", &bytes).is_ok());
    for n in 0..bytes.len() {
        assert!(
            C3Mesh::parse(*b"PHY2", &bytes[..n]).is_err(),
            "prefix of {n} bytes"
        );
    }
}
#[test]
fn indices_must_reference_existing_vertices() {
    assert!(C3Mesh::parse(*b"PHY2", &mesh_bytes(0)).is_ok());
    assert!(C3Mesh::parse(*b"PHY2", &mesh_bytes(1)).is_err());
    assert!(C3Mesh::parse(*b"PHY2", &mesh_bytes(u16::MAX)).is_err());
}
