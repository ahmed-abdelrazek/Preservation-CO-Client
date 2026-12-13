use super::*;
#[test]
fn invalid_history_is_rejected() {
    for names in [
        vec![" ".into()],
        vec!["A".into(), "a".into()],
        vec!["A\n".into()],
        vec!["abcdefghijklmnop".into()],
        vec!["A".into(); 11],
    ] {
        assert!(validate(&names).is_err())
    }
}
#[test]
fn history_roundtrip_and_replace() {
    let dir = std::env::temp_dir().join(format!("account-history-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("history.json");
    write(&path, &["Test".into()]).unwrap();
    assert_eq!(read(&path).unwrap(), vec!["Test"]);
    write(&path, &["Another".into()]).unwrap();
    assert_eq!(read(&path).unwrap(), vec!["Another"]);
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}
