use super::quad;

#[test]
fn sprite_quad_keeps_its_winding_and_uvs() {
    let vertices = quad([0.0, 0.0], [100.0, 50.0], [200.0, 100.0]);
    assert_eq!(vertices.len(), 6);
    assert_eq!(
        vertices.iter().map(|v| v.position).collect::<Vec<_>>(),
        [
            [-1.0, 1.0, 0.9],
            [0.0, 1.0, 0.9],
            [0.0, 0.0, 0.9],
            [-1.0, 1.0, 0.9],
            [0.0, 0.0, 0.9],
            [-1.0, 0.0, 0.9],
        ]
    );
    assert_eq!(
        vertices.iter().map(|v| v.uv).collect::<Vec<_>>(),
        [
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
        ]
    );
}
