use super::*;
fn sample() -> Vec<u8> {
    let mut b = Vec::new();
    for name in [b"test".as_slice(), b"1.tga".as_slice()] {
        b.extend_from_slice(&(name.len() as u32).to_le_bytes());
        b.extend_from_slice(name);
    }
    for n in [4u32, 1, 2, 1] {
        b.extend_from_slice(&n.to_le_bytes());
    }
    for f in [1.0f32, 2.0, 3.0, 0.5, 4.0] {
        b.extend_from_slice(&f.to_le_bytes());
    }
    for f in Matrix4::IDENTITY.values {
        b.extend_from_slice(&f.to_le_bytes());
    }
    b.extend_from_slice(&0u32.to_le_bytes());
    b
}
#[test]
fn particle_arrays_and_empty_frame_have_distinct_layouts() {
    let s = C3ParticleSystem::parse(&sample()).unwrap();
    assert_eq!(s.frames[0].particles[0].size, 4.0);
    assert_eq!(s.frames[0].particles[0].position.y, 2.0);
    assert!(s.frames[1].particles.is_empty());
}
#[test]
fn every_truncated_prefix_and_oversized_frame_is_rejected() {
    let mut b = sample();
    for n in 0..b.len() {
        assert!(C3ParticleSystem::parse(&b[..n]).is_err());
    }
    b[29..33].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(C3ParticleSystem::parse(&b).is_err());
}
