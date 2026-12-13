use super::*;

#[test]
fn non_finite_clock_samples_the_first_frame_instead_of_producing_nan() {
    let mut second = Matrix4::IDENTITY;
    second.values[12] = 10.0;
    let motion = C3Motion {
        bone_count: 1,
        frame_count: 10,
        keys: vec![
            MotionKey {
                frame: 0,
                bone_matrices: vec![Matrix4::IDENTITY],
            },
            MotionKey {
                frame: 8,
                bone_matrices: vec![second],
            },
        ],
        morph_count: 0,
        morph_values: Vec::new(),
    };
    for clock in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let matrix = motion.matrix_at(0, clock);
        assert!(matrix.values.iter().all(|v| v.is_finite()), "{clock}");
        assert_eq!(matrix.values[12], 0.0);
    }
    assert_eq!(motion.matrix_at(0, 4.0).values[12], 5.0);
}

#[test]
fn legacy_motion_without_bones_cannot_size_an_unbounded_allocation() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0_u32.to_le_bytes()); // bone count
    bytes.extend_from_slice(&u32::MAX.to_le_bytes()); // frame count
    bytes.extend_from_slice(&[0; 4]); // not KKEY/ZKEY/XKEY
    assert!(C3Motion::parse(&bytes).is_err());
}
