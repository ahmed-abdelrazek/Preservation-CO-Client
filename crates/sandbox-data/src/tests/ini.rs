use super::*;

#[test]
fn gui_section_comments_keep_controls_separate_and_values_literal() {
    let catalog = SectionCatalog::parse(b"[130-1503] // native status button\nx=502\ny=94\n[132-1130] ; name\nx=51\nvalue=data/a#b.dds\n[other] # comment\nx=7\n[invalid] garbage\n");
    assert_eq!(catalog.len(), 3);
    assert_eq!(catalog.section("130-1503").unwrap().first("x"), Some("502"));
    assert_eq!(catalog.section("132-1130").unwrap().first("x"), Some("51"));
    assert_eq!(
        catalog.section("132-1130").unwrap().first("value"),
        Some("data/a#b.dds")
    );
    assert_eq!(catalog.diagnostics().len(), 1);
}

#[test]
fn parser_indexes_every_valid_entry_without_hiding_bad_lines() {
    let catalog = IdPathCatalog::parse(
        b"; exact catalog\r\n100=c3\\body.c3\r\nbad=line\r\n200=texture.dds\r\n",
    );

    assert_eq!(catalog.len(), 2);
    assert_eq!(
        catalog.get(100).map(VirtualPath::as_str),
        Some("c3/body.c3")
    );
    assert_eq!(
        catalog.get(200).map(VirtualPath::as_str),
        Some("texture.dds")
    );
    assert_eq!(catalog.diagnostics().len(), 1);
    assert_eq!(catalog.diagnostics()[0].line, 3);
}

#[test]
fn section_parser_retains_repeated_properties_and_reports_orphans() {
    let catalog = SectionCatalog::parse(
        b"orphan=yes\r\n[410000]\r\nPart=2\r\nMesh0=410000\r\nMesh0=410001\r\n",
    );

    assert_eq!(catalog.len(), 1);
    assert_eq!(catalog.sections()[0].name, "410000");
    assert_eq!(catalog.sections()[0].first("part"), Some("2"));
    assert_eq!(catalog.sections()[0].properties().len(), 3);
    assert_eq!(catalog.diagnostics().len(), 1);
    assert_eq!(catalog.diagnostics()[0].line, 1);
}

#[test]
fn named_section_iterator_preserves_duplicate_authoring_order() {
    let catalog = SectionCatalog::parse(
            b"[MagicSkillType4000]\r\nFrame0=missing.dds\r\n[other]\r\nFrame0=x.dds\r\n[magicskilltype4000]\r\nFrame0=valid.dds\r\n",
        );
    let frames = catalog
        .sections_named("MagicSkillType4000")
        .filter_map(|section| section.first("Frame0"))
        .collect::<Vec<_>>();
    assert_eq!(frames, ["missing.dds", "valid.dds"]);
    assert_eq!(
        catalog
            .sections_named("MagicSkillType4000")
            .next_back()
            .and_then(|section| section.first("Frame0")),
        Some("valid.dds")
    );
}

#[test]
fn section_parser_accepts_tq_double_slash_comments() {
    let catalog = SectionCatalog::parse(
            b"// exact TQ catalogue comment\r\n[Item710001]\r\nFrameAmount=1\r\nFrame0=data/ItemMinIcon/710001.dds\r\n",
        );

    assert!(catalog.diagnostics().is_empty());
    assert_eq!(
        catalog
            .section("Item710001")
            .and_then(|section| section.first("Frame0")),
        Some("data/ItemMinIcon/710001.dds")
    );
}
