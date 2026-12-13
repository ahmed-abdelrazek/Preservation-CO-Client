use super::*;
#[test]
fn indexed_records_preserve_unknown_fields_and_reject_truncation() {
    let mut bytes = vec![0; 1592];
    bytes[..4].copy_from_slice(&1_u32.to_le_bytes());
    bytes[4..8].copy_from_slice(&10450_u32.to_le_bytes());
    bytes[8..12].copy_from_slice(&1045_u32.to_le_bytes());
    bytes[16..25].copy_from_slice(b"FastBlade");
    let c = Catalog::parse(&bytes).unwrap();
    let d = &c.records[&(1045, 0)];
    assert_eq!(d.name, "FastBlade");
    assert_eq!(d.raw.len(), 1584);
    assert!(Catalog::parse(&bytes[..bytes.len() - 1]).is_err());
    bytes[4] = 0;
    assert!(Catalog::parse(&bytes).is_err());
}
