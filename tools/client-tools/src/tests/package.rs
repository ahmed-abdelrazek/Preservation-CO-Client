use super::*;
use std::io::Read;

#[test]
fn package_roundtrip_excludes_unlisted_private_material() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("client-package-{}-{nonce}", std::process::id()));
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::create_dir_all(root.join("references")).unwrap();
    fs::write(root.join("README.md"), b"public source\n").unwrap();
    fs::write(root.join("references/private.txt"), b"must stay private").unwrap();
    fs::write(root.join("tools/source-package.txt"), "README.md\n").unwrap();
    run(&[root.clone().into_os_string()]).unwrap();
    let path = root.join("dist/Preservation-Conquer-Skeleton-Source.zip");
    let first = fs::read(&path).unwrap();
    run(&[root.clone().into_os_string()]).unwrap();
    assert_eq!(fs::read(&path).unwrap(), first);
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(first)).unwrap();
    assert_eq!(zip.len(), 1);
    let mut entry = zip.by_index(0).unwrap();
    assert_eq!(entry.name().unwrap(), "README.md");
    let mut text = String::new();
    entry.read_to_string(&mut text).unwrap();
    assert_eq!(text, "public source\n");
    fs::write(root.join("tools/source-package.txt"), "references/\n").unwrap();
    assert!(run(&[root.clone().into_os_string()]).is_err());
    // The fixture is confined to this newly created temporary directory.
    assert!(root.starts_with(std::env::temp_dir()));
    fs::remove_dir_all(root).unwrap();
}
