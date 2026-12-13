use super::*;

#[test]
fn detects_content_and_membership_changes_and_preserves_existing_baseline() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let temp = std::env::temp_dir().join(format!("reference-{}-{nonce}", std::process::id()));
    let root = temp.join("installation");
    fs::create_dir_all(root.join("ini")).unwrap();
    for path in [
        "Conquer.exe",
        "Net.dll",
        "data.wdf",
        "c3.wdf",
        "ini/GameMap.dat",
    ] {
        fs::write(root.join(path), b"abc").unwrap();
    }
    fs::write(root.join("version.dat"), b"5065").unwrap();
    let args = [
        root.clone().into_os_string(),
        temp.join("baseline.json").into_os_string(),
    ];
    snapshot(&args).unwrap();
    verify(&args).unwrap();
    assert!(snapshot(&args).is_err());
    assert_eq!(
        identify(&root.join("Conquer.exe")).unwrap().sha256,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    fs::write(root.join("Conquer.exe"), b"abd").unwrap();
    assert!(verify(&args).is_err());
    fs::write(root.join("Conquer.exe"), b"abc").unwrap();
    fs::write(root.join("extra.txt"), b"extra").unwrap();
    assert!(verify(&args).is_err());
    fs::remove_file(root.join("extra.txt")).unwrap();
    fs::remove_file(root.join("Net.dll")).unwrap();
    assert!(verify(&args).is_err());
    assert!(temp.starts_with(std::env::temp_dir()));
    fs::remove_dir_all(temp).unwrap();
}

#[test]
fn rejects_nonportable_or_escaping_manifest_names() {
    for name in [
        "../file", "/file", "C:/file", "a\\b", "a//b", "a/./b", "a\nb",
    ] {
        assert!(validate_name(name).is_err(), "{name}");
    }
    assert!(validate_name("ini/GameMap.dat").is_ok());
}
