use super::*;
#[test]
fn native_shape_and_motion_build_finite_elapsed_history_without_wrapping() {
    let mut bytes = Vec::new();
    bytes.extend(1u32.to_le_bytes());
    bytes.push(b't');
    bytes.extend(1u32.to_le_bytes());
    bytes.extend(2u32.to_le_bytes());
    for value in [0f32, 0., 0., 0., 1., 0.] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0u32.to_le_bytes());
    bytes.extend(2u32.to_le_bytes());
    let mut shape = C3Shape::parse(&bytes).unwrap();
    for n in 0..bytes.len() {
        assert!(C3Shape::parse(&bytes[..n]).is_err());
    }
    let mut motion = 2u32.to_le_bytes().to_vec();
    let mut translated = Matrix4::IDENTITY;
    translated.values[12] = 10.;
    for matrix in [Matrix4::IDENTITY, translated] {
        for value in matrix.values {
            motion.extend(value.to_le_bytes());
        }
    }
    shape.motion(&motion).unwrap();
    let (mesh, clip) = shape.ribbon().unwrap();
    assert_eq!((mesh.vertices.len(), mesh.alpha_indices.len()), (6, 12));
    assert_eq!(
        clip.matrix_at(0, 1.).transform_point(Vector3::default()).x,
        10.
    );
    assert_eq!(
        clip.matrix_at(2, 1.).transform_point(Vector3::default()).x,
        0.
    );
    assert!(shape.motion(&motion[..motion.len() - 1]).is_err());
}
