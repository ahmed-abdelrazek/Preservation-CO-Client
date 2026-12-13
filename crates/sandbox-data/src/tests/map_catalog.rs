use super::*;

#[test]
fn parses_null_terminated_paths_without_hard_coding_map_ids() {
    let mut bytes = 1_u32.to_le_bytes().to_vec();
    bytes.extend_from_slice(&1002_u32.to_le_bytes());
    bytes.extend_from_slice(&19_u32.to_le_bytes());
    bytes.extend_from_slice(b"map/map/plain.DMap\0");
    bytes.extend_from_slice(&256_u32.to_le_bytes());
    let catalog = GameMapCatalog::parse(&bytes).unwrap();
    assert_eq!(
        catalog.get(1002).unwrap().dmap_path.as_str(),
        "map/map/plain.DMap"
    );
    assert_eq!(
        catalog
            .records()
            .map(|record| record.id)
            .collect::<Vec<_>>(),
        [1002]
    );
}

#[test]
fn extension_catalogues_round_trip_and_cannot_shadow_stock_ids() {
    let record = GameMapRecord {
        id: 9001,
        dmap_path: VirtualPath::try_from("map/map/champaign.DMap").unwrap(),
        tile_size: 128,
    };
    let extension = GameMapCatalog::parse(&GameMapCatalog::encode(&[record]).unwrap()).unwrap();
    assert_eq!(extension.get(9001).unwrap().tile_size, 128);

    let mut base = extension.clone();
    assert!(base.merge_distinct(extension).is_err());
}
