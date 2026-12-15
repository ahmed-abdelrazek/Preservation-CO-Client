use super::*;
pub fn run(args: &[OsString]) -> Result<()> {
    if size_of::<usize>() != 4 {
        return Err("Build the Windows x86 launcher".into());
    }
    if args.len() == 1 && args[0] == "--fixture" {
        return fixture();
    }
    let exe = std::env::current_exe()?.canonicalize()?;
    let dll = exe
        .parent()
        .unwrap()
        .join("reference_hook.dll")
        .canonicalize()?;
    let (_dll_lock, _) = locked(&dll, None)?;
    if args.len() == 1 && args[0] == "--smoke" {
        return smoke(&exe, &dll);
    }
    let wait = args.len() == 3 && args[0] == "--client" && args[2] == "--wait";
    if (!wait && args.len() != 2)
        || (args[0] != "--client" && args[0] != "--trace-client" && args[0] != "--capture-client")
    {
        return Err("Usage: reference-launcher --client <prepared-client-directory> [--wait] | --trace-client <directory> | --capture-client <directory> | --smoke | --inspect <PE32>".into());
    }
    let capture = args[0] == "--capture-client";
    let trace = args[0] == "--trace-client" || capture;
    let root = PathBuf::from(&args[1]).canonicalize()?;
    // Only a disposable VM transfer copy or prepared private-validation/server-lab copy; never launch the frozen assets tree.
    let vm_allowed = Path::new("C:\\Users\\Public\\Documents\\ConquerLab")
        .canonicalize()
        .is_ok_and(|allowed| {
            let prepared = root
                .parent()
                .and_then(Path::file_name)
                .and_then(OsStr::to_str)
                .and_then(|name| name.strip_prefix("5065-"))
                .is_some_and(|id| {
                    id.len() == 12 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
                });
            root.parent().and_then(Path::parent) == Some(allowed.as_path())
                && prepared
                && root.file_name() == Some(OsStr::new("client"))
        });
    let host_lab_allowed = {
        let components: Vec<_> = root.components().collect();
        let under_server_lab = components.windows(2).any(|w| {
            w[0].as_os_str() == OsStr::new("private-validation")
                && w[1].as_os_str() == OsStr::new("server-lab")
        });
        under_server_lab
            && root.file_name() == Some(OsStr::new("client"))
            && root
                .parent()
                .is_some_and(|parent| parent.join("CLIENT-PREPARED.json").is_file())
    };
    if !vm_allowed && !host_lab_allowed {
        return Err(
            "Use a prepared ConquerLab guest or private-validation/server-lab client copy".into(),
        );
    }
    let mut locks = Vec::new();
    let mut images = Vec::new();
    for (name, hash) in [
        (
            "Conquer.exe",
            "97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89",
        ),
        (
            "Net.dll",
            "89fc6bd533530684aca82dee5748ccea06bc0918986e057e6e158505a49fb3b0",
        ),
    ] {
        let path = root.join(name).canonicalize()?;
        let (file, bytes) = locked(&path, Some(hash))?;
        locks.push(file);
        images.push((path, bytes));
    }
    // Canonical paths use \\?\ on Windows. Keep those for identity checks, but
    // give the 2008 executable an ordinary DOS path for its own path handling.
    let legacy_root = PathBuf::from(
        root.as_os_str()
            .to_string_lossy()
            .strip_prefix(r"\\?\")
            .ok_or("Expected a local canonical DOS path")?,
    );
    let mut child = Command::new(legacy_root.join("Conquer.exe"))
        .arg("blacknull")
        .current_dir(&legacy_root)
        .spawn()?;
    match install(&mut child, &dll, &images, trace) {
        Ok((count, address, wire_address)) => {
            println!("5065 reference routing ready: PID {}, {count} imports; account 9958 -> loopback; game redirect preserved. Encryption unchanged.", child.id());
            if trace {
                monitor(&mut child, &dll, address, wire_address, capture)
            } else {
                if wait {
                    let _ = child.wait();
                }
                Ok(())
            }
        }
        Err(error) => {
            if child.try_wait()?.is_none() {
                child.kill().map_err(|e| {
                    format!("{error}; close new client {} manually: {e}", child.id())
                })?;
                let _ = child.wait();
            }
            Err(error)
        }
    }
}
