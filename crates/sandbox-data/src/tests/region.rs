use super::*;

#[test]
fn parses_supplied_5065_region_ini() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/5065/ini/region.ini"
    ))
    .unwrap();
    let cat = Catalog::parse(&bytes);
    assert!(!cat.entries().is_empty());

    let gate = cat.sub_region(1002, [438, 421]).unwrap();
    assert_eq!(gate.name, "TwinCity");
    assert_eq!(gate.effect.as_deref(), Some("TwinCity"));
    assert_eq!(
        [gate.x, gate.y, gate.width, gate.height],
        [348, 209, 160, 225]
    );
    assert!(cat.sub_region(1002, [444, 453]).is_none());

    let tc_default = cat.map_region(1002).unwrap();
    assert_eq!(tc_default.name, "CentralPlain");
    assert_eq!(tc_default.effect.as_deref(), Some("WindPlain"));

    let bi_default = cat.map_region(1015).unwrap();
    assert_eq!(bi_default.name, "ReedIsland");
    assert_eq!(bi_default.effect.as_deref(), Some("ReedIsland"));

    assert!(
        cat.sub_region(1002, [400, 350])
            .is_some_and(|r| r.kind == 4)
    );
}
