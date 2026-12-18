use super::*;
pub(super) fn digest(bytes: &[u8]) -> String {
    sandbox_net::crypto::digest_hex(Sha256::digest(bytes))
}

/// Make native GBK dumps ASCII SQL without re-encoding database string bytes.
pub(super) fn ascii_sql(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut output = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"--") {
            let end = bytes[i..]
                .iter()
                .position(|&b| b == b'\n')
                .map(|n| i + n + 1)
                .unwrap_or(bytes.len());
            if bytes[i..end].is_ascii() {
                output.extend_from_slice(&bytes[i..end]);
            } else {
                output.extend_from_slice(
                    b"-- Native non-ASCII comment omitted; data literals are preserved.\n",
                );
            }
            i = end;
            continue;
        }
        if bytes[i] == b'\'' {
            let start = i;
            i += 1;
            let mut decoded = Vec::new();
            let mut closed = false;
            while i < bytes.len() {
                let b = bytes[i];
                i += 1;
                if b == b'\'' {
                    if i < bytes.len() && bytes[i] == b'\'' {
                        decoded.push(b'\'');
                        i += 1;
                        continue;
                    }
                    closed = true;
                    break;
                }
                if b == b'\\' {
                    let escaped = *bytes.get(i).ok_or("Truncated native SQL escape")?;
                    i += 1;
                    match escaped {
                        b'0' => decoded.push(0),
                        b'n' => decoded.push(b'\n'),
                        b'r' => decoded.push(b'\r'),
                        b't' => decoded.push(b'\t'),
                        b'b' => decoded.push(8),
                        b'Z' => decoded.push(26),
                        b'%' | b'_' => {
                            decoded.push(b'\\');
                            decoded.push(escaped)
                        }
                        other => decoded.push(other),
                    }
                } else {
                    decoded.push(b);
                }
            }
            if !closed {
                return Err("Unterminated native SQL literal".into());
            }
            if bytes[start..i].is_ascii() {
                output.extend_from_slice(&bytes[start..i]);
            } else {
                output.extend_from_slice(b"0x");
                for b in decoded {
                    output.extend_from_slice(format!("{b:02X}").as_bytes());
                }
            }
            continue;
        }
        if !bytes[i].is_ascii() {
            return Err("Non-ASCII SQL identifier or unrecognized native dump encoding".into());
        }
        output.push(bytes[i]);
        i += 1;
    }
    Ok(output)
}

pub fn normalize(args: &[OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err("normalize-server-sql <native-dump.sql> <new-ascii.sql>".into());
    }
    let input = Path::new(&args[0]);
    let output = Path::new(&args[1]);
    if output.exists() || fs::metadata(input)?.len() > 128 * 1024 * 1024 {
        return Err("Use a bounded dump and a new SQL output".into());
    }
    let bytes = ascii_sql(&fs::read(input)?)?;
    if !bytes.windows(12).any(|b| b == b"CREATE TABLE") {
        return Err("Native SQL has no table definitions".into());
    }
    fs::write(output, &bytes)?;
    println!(
        "Wrote ASCII SQL preserving native string bytes; SHA256 {}",
        digest(&bytes)
    );
    Ok(())
}
const BASELINE_FILES: [&str; 5] = [
    "cq.sql",
    "Cn_Res.ini",
    "StrRes.ini",
    "native-lab-settings.json",
    "manifest.json",
];
pub(crate) fn payload(directory: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut files = BTreeMap::new();
    for name in BASELINE_FILES {
        let path = directory.join(name);
        let metadata = fs::symlink_metadata(&path)?;
        if !metadata.is_file()
            || metadata.file_type().is_symlink()
            || metadata.len() > 128 * 1024 * 1024
        {
            return Err("Unexpected baseline payload type or size".into());
        }
        files.insert(name.into(), fs::read(path)?);
    }
    let manifest: serde_json::Value = serde_json::from_slice(&files["manifest.json"])?;
    if manifest["schema"] != 1
        || manifest["sqlRoundTripVerified"] != true
        || manifest["preservesPlayerData"] != true
        || manifest["serverSha256"]
            != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351"
    {
        return Err("Expected a verified native SQL baseline".into());
    }
    for name in &BASELINE_FILES[..4] {
        if manifest["files"][*name]["sha256"] != digest(&files[*name]) {
            return Err("Baseline payload checksum mismatch".into());
        }
    }
    for asset in manifest["assets"].as_array().into_iter().flatten() {
        let relative = asset["path"]
            .as_str()
            .ok_or("Missing baseline asset path")?;
        safe_map_path(relative)?;
        let key = format!("assets/{relative}");
        let path = directory.join(&key);
        if !path.canonicalize()?.starts_with(directory.canonicalize()?) {
            return Err("Baseline map asset escapes payload directory".into());
        }
        let metadata = fs::symlink_metadata(&path)?;
        if !metadata.is_file()
            || metadata.file_type().is_symlink()
            || metadata.len() > 32 * 1024 * 1024
        {
            return Err("Invalid baseline map asset".into());
        }
        let bytes = fs::read(path)?;
        if asset["sha256"] != digest(&bytes) {
            return Err("Baseline map asset checksum mismatch".into());
        }
        files.insert(key, bytes);
    }
    Ok(files)
}
pub(crate) fn safe_map_path(path: &str) -> Result<()> {
    if !path.starts_with("map/")
        || path.contains(['\\', ':'])
        || path
            .split('/')
            .any(|p| p.is_empty() || p == "." || p == "..")
        || !path.is_ascii()
    {
        return Err("Expected a relative map asset path".into());
    }
    Ok(())
}
pub fn promote(args: &[OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err("promote-server-baseline <repo> <verified-new-baseline-directory>".into());
    }
    let repo = Path::new(&args[0]).canonicalize()?;
    let source = Path::new(&args[1]).canonicalize()?;
    let target = repo.join("server/baseline").canonicalize()?;
    if !source.starts_with(&repo) || !target.starts_with(&repo) || source == target {
        return Err("Use a separate repository-local verified baseline".into());
    }
    let incoming = payload(&source)?;
    let incoming_manifest: serde_json::Value = serde_json::from_slice(&incoming["manifest.json"])?;
    if incoming_manifest["marketMapAlignmentPending"] == true
        || incoming_manifest["playerPositionRepairPending"] == true
    {
        return Err("Complete the Market map/player migration before promotion".into());
    }
    let previous = payload(&target)?;
    let new_digest = digest(&incoming["manifest.json"]);
    let old_digest = digest(&previous["manifest.json"]);
    if new_digest == old_digest {
        println!("Verified baseline is already active; nothing changed");
        return Ok(());
    }
    let history_root = repo
        .join("private-validation/server-baseline")
        .canonicalize()?;
    if !history_root.starts_with(&repo) {
        return Err("Unexpected baseline history root".into());
    }
    let archive = history_root.join(format!("history-{}", &old_digest[..16]));
    if archive.exists() {
        if payload(&archive)? != previous {
            return Err("Existing baseline history differs; preserve both versions".into());
        }
    } else {
        fs::create_dir(&archive)?;
        for (name, bytes) in &previous {
            let path = archive.join(name);
            fs::create_dir_all(path.parent().ok_or("Missing history parent")?)?;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)?;
            std::io::Write::write_all(&mut file, bytes)?;
            file.sync_all()?;
        }
    }
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    // Publish the manifest last. An interrupted update fails closed on file hashes;
    // the complete previous payload remains available for explicit restoration.
    let mut names = incoming
        .keys()
        .filter(|n| n.as_str() != "manifest.json")
        .cloned()
        .collect::<Vec<_>>();
    names.push("manifest.json".into());
    for name in names {
        let destination = target.join(&name);
        let parent = destination.parent().ok_or("Missing payload parent")?;
        fs::create_dir_all(parent)?;
        if !parent.canonicalize()?.starts_with(&target) {
            return Err("Baseline publication escapes target directory".into());
        }
        let staged = parent.join(format!(
            ".{}.incoming-{suffix}",
            destination
                .file_name()
                .ok_or("Missing payload filename")?
                .to_string_lossy()
        ));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staged)?;
        std::io::Write::write_all(&mut file, &incoming[&name])?;
        file.sync_all()?;
        drop(file);
        fs::rename(staged, destination)?;
    }
    if payload(&target)? != incoming {
        return Err("Promoted baseline differs from verified source".into());
    }
    println!(
        "Promoted verified SQL baseline; previous version preserved in {}",
        archive.display()
    );
    Ok(())
}

pub(crate) fn apply(repo: &Path, lab: &Path) -> Result<()> {
    let root = repo.join("server/baseline");
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("manifest.json"))?)?;
    if manifest["schema"] != 1
        || manifest["serverSha256"]
            != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351"
        || manifest["sqlRoundTripVerified"] != true
        || manifest["marketMapAlignmentPending"] == true
        || manifest["playerPositionRepairPending"] == true
    {
        return Err("Unverified SQL server baseline".into());
    }
    if let Some(expected) = manifest["marketNpcPositionsSha256"].as_str()
        && expected != digest(&fs::read(repo.join("tools/server-lab/market-npcs.json"))?)
    {
        return Err("Market placement dictionary changed after baseline verification".into());
    }
    for name in [
        "cq.sql",
        "Cn_Res.ini",
        "StrRes.ini",
        "native-lab-settings.json",
    ] {
        let bytes = fs::read(root.join(name))?;
        if manifest["files"][name]["sha256"] != digest(&bytes) {
            return Err(format!("Baseline file identity mismatch: {name}").into());
        }
    }
    let server = lab.join("server");
    if manifest["serverSha256"] != digest(&fs::read(server.join("GameServer/MsgServer.exe"))?)
        || manifest["canonicalMonsterNamesSha256"]
            != digest(&fs::read(
                repo.join("tools/localization/monster-names.json"),
            )?)
    {
        return Err("Baseline executable or reviewed name dictionary identity mismatch".into());
    }
    let cq = server.join("MYSQL/data/cq");
    let lab_path = lab.canonicalize()?;
    if cq.exists() {
        if !cq.canonicalize()?.starts_with(&lab_path)
            || fs::symlink_metadata(&cq)?.file_type().is_symlink()
        {
            return Err("Unexpected copied CQ database path".into());
        }
        // Only the newly created, verified disposable copy is removed. Original inputs remain.
        fs::remove_dir_all(&cq)?;
    }
    let destination = server.join("baseline");
    fs::create_dir(&destination)?;
    for name in ["cq.sql", "manifest.json", "native-lab-settings.json"] {
        fs::copy(root.join(name), destination.join(name))?;
    }
    fs::write(
        destination.join("cq.sql.sha256"),
        format!(
            "{}\n",
            manifest["files"]["cq.sql"]["sha256"]
                .as_str()
                .ok_or("Missing SQL digest")?
        ),
    )?;
    for name in ["Cn_Res.ini", "StrRes.ini"] {
        fs::copy(root.join(name), server.join("GameServer/ini").join(name))?;
    }
    let complete = payload(&root)?;
    for (key, bytes) in &complete {
        if let Some(relative) = key.strip_prefix("assets/") {
            safe_map_path(relative)?;
            let path = server.join("GameServer").join(relative);
            fs::create_dir_all(path.parent().ok_or("Missing map parent")?)?;
            if !path
                .parent()
                .ok_or("Missing map parent")?
                .canonicalize()?
                .starts_with(&lab_path)
            {
                return Err("Prepared map asset escapes lab directory".into());
            }
            fs::write(path, bytes)?;
        }
    }
    fs::copy(
        lab.join("source-manifest.json"),
        lab.join("original-source-manifest.json"),
    )?;
    let mut effective = BTreeMap::new();
    crate::baseline::collect(&server, &server, &mut effective)?;
    fs::write(
        lab.join("source-manifest.json"),
        serde_json::to_vec_pretty(&effective)?,
    )?;
    let mut prepared: serde_json::Value =
        serde_json::from_slice(&fs::read(lab.join("PREPARED.json"))?)?;
    prepared["database_mode"] = serde_json::json!(
        "Fresh CQ imported once from hash-verified SQL; existing player data is never reset on startup"
    );
    prepared["sql_baseline"] = serde_json::json!({"manifest_sha256":digest(&fs::read(root.join("manifest.json"))?),"runtime_files":effective.len()});
    prepared["map_overrides"] = manifest["assets"].clone();
    fs::write(
        lab.join("PREPARED.json"),
        serde_json::to_vec_pretty(&prepared)?,
    )?;
    println!(
        "Prepared SQL-first runtime: fresh CQ import required; original database files excluded"
    );
    Ok(())
}
