use super::*;
#[test]
fn audit_checks_case_insensitive_resources_once_and_reports_malformed_images() -> Result<()> {
    let root = std::env::temp_dir().join(format!(
        "content-audit-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    std::fs::create_dir(&root)?;
    image::RgbaImage::new(1, 1).save(root.join("Tile.png"))?;
    std::fs::write(root.join("bad.png"), b"invalid image")?;
    let mut assets = Assets::open(&root)?;
    let mut files = BTreeMap::new();
    check(&mut assets, &mut files, "tile.png", false);
    check(&mut assets, &mut files, "TILE.PNG", false);
    assert_eq!(files.len(), 1);
    assert!(files["tile.png"].is_none());
    check(&mut assets, &mut files, "bad.png", false);
    assert!(files["bad.png"].is_some());
    std::fs::remove_dir_all(root)?;
    Ok(())
}
