use super::*;
#[test]
fn database_credentials_require_one_valid_row_and_matching_packet() {
    let a = database_row("test1", "4\t7465737431\r\n").unwrap().unwrap();
    let mut p = vec![0; 52];
    p[4..9].copy_from_slice(b"test1");
    p[20..36].copy_from_slice(&a.password);
    p[36..43].copy_from_slice(b"Lab5065");
    assert_eq!(authenticate(&p, std::slice::from_ref(&a)).unwrap().id, 4);
    p[20] ^= 1;
    assert!(authenticate(&p, std::slice::from_ref(&a)).is_none());
    assert!(database_row("test1", "").unwrap().is_none());
    for row in ["0\t00", "4\txyz", "4\t00\n5\t00", "4", "4\t001", "4\t"] {
        assert!(database_row("test1", row).is_err());
    }
}
#[test]
fn transport_known_prefix_and_fragmentation() {
    let mut all = vec![0; 70000];
    Cipher::new(false).apply(&mut all);
    assert_eq!(&all[..3], &[0x45, 0x48, 0x5b]);
    let mut pieces = vec![0; 70000];
    let mut cipher = Cipher::new(false);
    for part in pieces.chunks_mut(7) {
        cipher.apply(part);
    }
    assert_eq!(all, pieces);
}
#[test]
fn rc5_reference_vector_and_redirect_layout() {
    let bytes = rc5_encrypt([0; 16], [0; 16]);
    assert_eq!(
        &bytes[..8],
        &[0x21, 0xa5, 0xdb, 0xee, 0x15, 0x4b, 0x8f, 0x6d]
    );
    let p = message(1055, 123, 456, "10.50.65.1", Some(5816));
    assert_eq!(p.len(), 32);
    assert_eq!(field(&p[12..28]), "10.50.65.1");
    assert_eq!(u16::from_le_bytes([p[0], p[1]]), 32);
    assert_ne!(admin_password(), [0; 16]);
}
