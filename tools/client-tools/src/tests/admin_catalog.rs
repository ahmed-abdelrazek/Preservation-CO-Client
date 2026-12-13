use super::*;
#[test]
fn binary_magic_rejects_wrong_length_and_index() {
    assert!(magic_names(&[]).is_err());
    assert!(magic_names(&4097u32.to_le_bytes()).is_err());
    let mut b = vec![0; 4 + 4 + 1584];
    b[..4].copy_from_slice(&1u32.to_le_bytes());
    b[4..8].copy_from_slice(&10001u32.to_le_bytes());
    b[8..12].copy_from_slice(&1000u32.to_le_bytes());
    b[16..23].copy_from_slice(b"Thunder");
    assert!(magic_names(&b).is_err());
    b[48..52].copy_from_slice(&1u32.to_le_bytes());
    assert_eq!(magic_names(&b).unwrap()[&(1000, 1)], "Thunder");
    b.pop();
    assert!(magic_names(&b).is_err());
}
