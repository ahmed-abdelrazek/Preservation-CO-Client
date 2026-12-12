mod native_icon;
// The icon is committed (icon/conquer.ico, extracted once from the original
// Conquer.exe's first RT_GROUP_ICON) so builds on every platform need no game files.
// The headless asset check still compares it with the supplied executable.
fn main() {
    let source = std::path::Path::new("icon/conquer.ico");
    println!("cargo:rerun-if-changed=native_icon.rs");
    println!("cargo:rerun-if-changed={}", source.display());
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));
    let icon = std::fs::read(source).expect("read committed game icon");
    assert!(!icon.is_empty(), "committed game icon is empty");
    native_icon::for_size(&icon, 16).expect("validate game icon small size");
    native_icon::for_size(&icon, 32).expect("validate game icon large size");
    std::fs::write(out.join("original.ico"), &icon).expect("write generated icon");
    if !std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|v| v == "windows") {
        return;
    }
    let rc = out.join("original.rc");
    std::fs::write(
        &rc,
        format!("1 ICON \"{}\"\n", out.join("original.ico").display()),
    )
    .expect("write resource definition");
    let object = out.join("original-resource.o");
    let status = std::process::Command::new("x86_64-w64-mingw32-windres")
        .args(["-i"])
        .arg(rc)
        .args(["-O", "coff", "-o"])
        .arg(&object)
        .status()
        .expect("Windows resource compiler in the dedicated build image");
    assert!(status.success(), "Windows icon resource compilation failed");
    println!("cargo:rustc-link-arg={}", object.display());
}
