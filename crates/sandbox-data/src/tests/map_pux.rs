use super::*;

fn push_sized(bytes: &mut Vec<u8>, value: &[u8]) {
    bytes.extend_from_slice(&(value.len() as u16).to_le_bytes());
    bytes.extend_from_slice(value);
}

fn group(bytes: &mut Vec<u8>, section: &str) {
    push_sized(bytes, b"label");
    push_sized(bytes, b"ANI\\MY.ANI");
    push_sized(bytes, section.as_bytes());
    for value in [5_u32, 6, 4, 1, u32::MAX] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
}

fn fixture(second_mask: u32) -> Vec<u8> {
    let mut bytes = [b"TqTerrain".as_slice(), &[0_u8; 7]].concat();
    bytes.extend_from_slice(&TERRAIN_TOKEN.to_le_bytes());
    bytes.extend_from_slice(&1_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u32.to_le_bytes());
    bytes.extend_from_slice(&TERRAIN_TOKEN.to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    group(&mut bytes, "Puzzle7");
    group(&mut bytes, "Puzzle8");
    bytes.extend_from_slice(&TERRAIN_TOKEN.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u32.to_le_bytes());
    bytes.push(2);
    bytes.extend_from_slice(&7_u16.to_le_bytes());
    bytes.extend_from_slice(&0x0000_000f_u32.to_le_bytes());
    bytes.extend_from_slice(&8_u16.to_le_bytes());
    bytes.extend_from_slice(&second_mask.to_le_bytes());
    bytes.extend_from_slice(&0_u32.to_le_bytes());
    bytes
}

#[test]
fn preserves_ordered_layer_masks_and_group_sources() {
    let layout = parse(&fixture(0x01ff_fff0)).expect("parse layered terrain");
    assert_eq!(layout.kind, "TqTerrain");
    assert_eq!((layout.columns, layout.rows), (1, 1));
    assert_eq!(layout.tiles, [7]);
    assert_eq!(layout.texture_groups.len(), 2);
    assert_eq!(layout.texture_groups[0].ani_path.as_str(), "ANI/MY.ANI");
    assert_eq!(layout.texture_groups[0].parameters, [5, 6, 4, 1, u32::MAX]);
    assert_eq!(
        layout.cell_layers[0],
        [
            PuzzleCellLayer {
                tile_id: 7,
                coverage_mask: 0x0000_000f,
            },
            PuzzleCellLayer {
                tile_id: 8,
                coverage_mask: 0x01ff_fff0,
            },
        ]
    );
}

#[test]
fn rejects_overlapping_layer_coverage() {
    let error = parse(&fixture(0x0000_0010 | 0x0000_0001)).unwrap_err();
    assert!(error.to_string().contains("overlaps earlier coverage"));
}

#[test]
fn rejects_coverage_outside_the_5x5_mask() {
    let error = parse(&fixture(0x0200_0000)).unwrap_err();
    assert!(error.to_string().contains("outside the 5x5 terrain mask"));
}
