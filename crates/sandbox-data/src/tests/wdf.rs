use super::*;

#[test]
fn monster_model_id_matches_the_target_archive() {
    let path = VirtualPath::try_from("c3\\monster\\104N\\104000000.c3").unwrap();

    assert_eq!(path_id(&path).unwrap(), 0xB8D9_C538);
}

#[test]
fn case_and_separator_variants_address_the_same_entry() {
    let forward = VirtualPath::try_from("c3/monster/104n/104000000.c3").unwrap();
    let windows = VirtualPath::try_from("C3\\MONSTER\\104N\\104000000.C3").unwrap();
    assert_eq!(path_id(&forward), path_id(&windows));
}

#[test]
fn directory_parser_rejects_entries_outside_the_archive() {
    let header_bytes = [0x50, 0x46, 0x44, 0x57, 1, 0, 0, 0, 12, 0, 0, 0];
    let header = WdfHeader::parse(&header_bytes).unwrap();
    let entry_bytes = [1, 0, 0, 0, 90, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0];

    assert!(WdfDirectory::parse(header, &entry_bytes, 100).is_err());
}
