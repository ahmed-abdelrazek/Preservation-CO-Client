use super::*;

#[test]
fn parses_categories_children_and_direct_destinations() {
    let ini = b"[1002-1]\ntitle=Requisite~purchase\nid=10\nmapid=1002\n[1002-1-1]\ntitle=Purchase~weapons\nparentid=10\nposx=452\nposy=332\nnpcid=5\nradius=2\nmark=Hello\\bWorld\n[1002-4]\ntitle=Go~to~Market\nid=013\nmapid=1002\nposx=437\nposy=441\nradius=2\nnpcid=10080\n";
    let cat = Catalog::from_ini(ini);
    let top = cat.categories_for_map(1002);
    assert_eq!(top.len(), 2);
    assert_eq!(top[0].title, "Requisite purchase");
    assert_eq!(top[0].position, None);
    assert_eq!(top[1].position, Some([437, 441]));
    let kids = cat.children(top[0].id);
    assert_eq!(kids.len(), 1);
    assert_eq!(kids[0].title, "Purchase weapons");
    assert_eq!(kids[0].position, Some([452, 332]));
    assert_eq!(kids[0].mark, "Hello\nWorld");
    assert!(cat.categories_for_map(9999).is_empty());
    assert!(cat.children(0).is_empty());
}

#[test]
fn decrypts_supplied_5065_map_destination_dat() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/5065/ini/MapDestination.dat"
    ))
    .unwrap();
    let cat = Catalog::parse(&bytes).unwrap();
    let tc = cat.categories_for_map(1002);
    assert!(!tc.is_empty());
    let first_children = cat.children(tc[0].id);
    assert!(
        !first_children.is_empty(),
        "Twin City first category should have destinations"
    );
}
