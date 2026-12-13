use super::*;
#[test]
fn guest_payload_uses_only_frozen_paths_and_rejects_binary_modification() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let repo = std::env::temp_dir().join(format!("guest-client-{}-{nonce}", std::process::id()));
    let lab = repo.join("private-validation/lab");
    fs::create_dir_all(lab.join("client")).unwrap();
    fs::create_dir_all(repo.join("private-validation/baselines")).unwrap();
    fs::write(lab.join("client/Conquer.exe"), b"synthetic original").unwrap();
    fs::write(
        lab.join("client/Conquer.exe.manifest"),
        b"must not transfer",
    )
    .unwrap();
    let identity = baseline::identify(&lab.join("client/Conquer.exe")).unwrap();
    let manifest = repo.join("private-validation/baselines/5065-original.json");
    fs::write(
        &manifest,
        serde_json::to_vec(
            &json!({"schema":1,"client_version":"5065","files":{"Conquer.exe":identity}}),
        )
        .unwrap(),
    )
    .unwrap();
    fs::write(lab.join("CLIENT-PREPARED.json"),serde_json::to_vec(&json!({"source_and_copy_verified":true,"source_manifest":baseline::identify(&manifest).unwrap()})).unwrap()).unwrap();
    let args = [repo.clone().into_os_string(), lab.clone().into_os_string()];
    run(&args).unwrap();
    let mut zip =
        zip::ZipArchive::new(fs::File::open(lab.join("guest-client.zip")).unwrap()).unwrap();
    assert_eq!(zip.len(), 1);
    assert_eq!(zip.by_index(0).unwrap().name().unwrap(), "Conquer.exe");
    drop(zip);
    assert!(run(&args).is_err());
    fs::remove_file(lab.join("guest-client.zip")).unwrap();
    fs::write(lab.join("client/Conquer.exe"), b"modified binary").unwrap();
    assert!(run(&args).is_err());
    assert!(!lab.join("guest-client.zip").exists());
    assert!(repo.starts_with(std::env::temp_dir()));
    fs::remove_dir_all(repo).unwrap();
}
