use super::*;
#[test]
fn title_and_taskbar_select_their_native_sizes() {
    let mut ico = vec![0; 40];
    ico[2] = 1;
    ico[4] = 2;
    for (i, size) in [16_u8, 32].into_iter().enumerate() {
        let p = 6 + i * 16;
        ico[p] = size;
        ico[p + 1] = size;
        ico[p + 8] = 1;
        ico[p + 12] = (38 + i) as u8;
        ico[38 + i] = (i + 1) as u8;
    }
    assert_eq!(*for_size(&ico, 16).unwrap().last().unwrap(), 1);
    assert_eq!(*for_size(&ico, 32).unwrap().last().unwrap(), 2);
    for end in 0..ico.len() {
        assert!(for_size(&ico[..end], 32).is_err());
    }
}
#[test]
fn malformed_pe_offsets_are_rejected_without_panics() {
    for n in [0, 2, 63, 64, 128, 512] {
        let mut b = vec![0; n];
        if n >= 2 {
            b[..2].copy_from_slice(b"MZ");
        }
        assert!(extract(&b).is_err());
    }
    let mut b = vec![0; 64];
    b[..2].copy_from_slice(b"MZ");
    b[60..64].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(extract(&b).is_err());
}
