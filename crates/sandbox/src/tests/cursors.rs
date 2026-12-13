use super::*;
#[test]
fn malformed_cursor_offsets_and_hotspots_are_rejected() {
    for b in [vec![], vec![0; 22], b"RIFF\0\0\0\0ACON".to_vec()] {
        assert!(cur(&b).is_err());
        assert!(ani(&b).is_err());
    }
}
#[test]
fn dib_mask_and_hotspot_are_preserved() {
    let mut b = vec![0u8; 22 + 40 + 8];
    b[2] = 2;
    b[4] = 1;
    b[6] = 1;
    b[7] = 1;
    b[14..18].copy_from_slice(&48u32.to_le_bytes());
    b[18..22].copy_from_slice(&22u32.to_le_bytes());
    b[22..26].copy_from_slice(&40u32.to_le_bytes());
    b[26..30].copy_from_slice(&1u32.to_le_bytes());
    b[30..34].copy_from_slice(&2u32.to_le_bytes());
    b[34] = 1;
    b[36] = 32;
    b[62..66].copy_from_slice(&[10, 20, 30, 255]);
    assert_eq!(cur(&b).unwrap().rgba, vec![30, 20, 10, 255]);
    for length in 0..b.len() {
        assert!(cur(&b[..length]).is_err());
    }
    b[66] = 128;
    assert_eq!(cur(&b).unwrap().rgba[3], 0);
    b[10] = 2;
    assert!(cur(&b).is_err());
}
