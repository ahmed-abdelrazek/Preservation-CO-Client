use super::*;

#[test]
fn rejects_a_tile_grid_larger_than_the_payload() {
    let mut bytes = [0_u8; 272];
    bytes[..7].copy_from_slice(b"PUZZLE2");
    bytes[8..24].copy_from_slice(b"ani/newplain.ani");
    bytes[264..268].copy_from_slice(&2_i32.to_le_bytes());
    bytes[268..272].copy_from_slice(&2_i32.to_le_bytes());
    assert!(PuzzleLayout::parse(&bytes).is_err());
}
