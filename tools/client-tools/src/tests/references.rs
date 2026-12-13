use super::*;
#[test]
fn source_filter_keeps_licenses_and_code_but_excludes_build_outputs() {
    for path in [
        "src/reader.rs",
        "third_party/LICENSE",
        "Cargo.lock",
        "Dockerfile",
    ] {
        assert!(!excluded(Path::new(path), true));
    }
    for path in ["bin", "obj", ".git", "target", "old.rar", "hook.dll"] {
        assert!(excluded(Path::new(path), true));
    }
    assert!(!excluded(Path::new("Conquer.exe"), false));
}
