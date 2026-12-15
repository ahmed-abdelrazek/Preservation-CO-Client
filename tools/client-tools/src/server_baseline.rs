//! SQL-first runtime baseline. The frozen imported server remains an independent reference.
use crate::Result;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::{collections::BTreeMap, ffi::OsString, fs, path::Path};

pub fn unpack(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("unpack-vm-export <repo> <snapshot.zip> <new-private-directory>".into());
    }
    let repo = Path::new(&args[0]).canonicalize()?;
    let archive = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    if output.exists()
        || !output
            .parent()
            .ok_or("Missing output parent")?
            .canonicalize()?
            .starts_with(repo.join("private-validation").canonicalize()?)
    {
        return Err("Use a new private snapshot directory".into());
    }
    let receipt: serde_json::Value =
        serde_json::from_slice(&fs::read(archive.with_extension("receipt.json"))?)?;
    if receipt["authenticated"] != true
        || receipt["peer"] != "10.50.65.2"
        || receipt["sha256"] != digest(&fs::read(archive)?)
    {
        return Err("Snapshot transport receipt mismatch".into());
    }
    let mut zip = zip::ZipArchive::new(fs::File::open(archive)?)?;
    if zip.len() > 16 {
        return Err("Too many native snapshot entries".into());
    }
    let allowed = [
        "cq.sql",
        "counts.tsv",
        "monster-details.tsv",
        "generators.tsv",
        "maps.tsv",
        "actions.tsv",
        "Cn_Res.ini",
        "StrRes.ini",
        "native-lab-settings.json",
        "snapshot.json",
    ];
    let mut files = BTreeMap::new();
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let name = entry.name()?.into_owned();
        total = total
            .checked_add(entry.size())
            .ok_or("Snapshot size overflow")?;
        if !allowed.contains(&name.as_str())
            || entry.size() > 128 * 1024 * 1024
            || total > 256 * 1024 * 1024
            || entry.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000)
        {
            return Err("Unexpected native snapshot entry".into());
        }
        let mut bytes = Vec::new();
        entry
            .by_ref()
            .take(128 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 != entry.size() || files.insert(name, bytes).is_some() {
            return Err("Duplicate or truncated snapshot entry".into());
        }
    }
    let manifest: serde_json::Value = serde_json::from_slice(
        files
            .get("snapshot.json")
            .ok_or("Missing snapshot manifest")?,
    )?;
    if manifest["schema"] != 1
        || manifest["serverSha256"]
            != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351"
        || manifest["preservesPlayerData"] != true
    {
        return Err("Native snapshot identity mismatch".into());
    }
    let entries = manifest["files"]
        .as_array()
        .ok_or("Missing snapshot identities")?;
    if entries.len() + 1 != files.len() {
        return Err("Snapshot manifest file count mismatch".into());
    }
    let mut seen = std::collections::BTreeSet::new();
    for entry in entries {
        let name = entry["path"].as_str().ok_or("Missing snapshot file path")?;
        let bytes = files.get(name).ok_or("Missing declared snapshot file")?;
        if name == "snapshot.json"
            || !seen.insert(name)
            || entry["sha256"] != digest(bytes)
            || entry["bytes"] != bytes.len()
        {
            return Err("Snapshot file identity mismatch".into());
        }
    }
    fs::create_dir(output)?;
    for (name, bytes) in files {
        fs::write(output.join(name), bytes)?;
    }
    println!(
        "Verified and unpacked {} native snapshot files",
        entries.len()
    );
    Ok(())
}

fn fingerprints(path: &Path) -> Result<BTreeMap<String, (u64, String, String)>> {
    let mut result = BTreeMap::new();
    for line in fs::read_to_string(path)?.lines() {
        let fields = line.split('\t').collect::<Vec<_>>();
        if fields.len() != 4 || fields[2].len() != 64 || fields[3].len() != 64 {
            return Err("Invalid database fingerprint row".into());
        }
        if result
            .insert(
                fields[0].to_owned(),
                (
                    fields[1].parse()?,
                    fields[2].to_owned(),
                    fields[3].to_owned(),
                ),
            )
            .is_some()
        {
            return Err("Duplicate database fingerprint".into());
        }
    }
    if result.is_empty() {
        return Err("Empty database fingerprint".into());
    }
    Ok(result)
}

pub fn finalize(args: &[OsString]) -> Result<()> {
    if !(5..=6).contains(&args.len()) {
        return Err("finalize-server-baseline <repo> <snapshot> <patched-db-test> <roundtrip-test> <new-output> [existing-baseline-for-refresh]".into());
    }
    let repo = Path::new(&args[0]);
    let source = Path::new(&args[1]);
    let patched = Path::new(&args[2]);
    let roundtrip = Path::new(&args[3]);
    let output = Path::new(&args[4]);
    if output.exists() {
        return Err("Preserve the existing baseline; choose a new output".into());
    }
    let original = fingerprints(&patched.join("before.tsv"))?;
    let target = fingerprints(&patched.join("after.tsv"))?;
    let applied = patched.join("applied-patch.json");
    let patch: serde_json::Value = if applied.is_file() {
        serde_json::from_slice(&fs::read(&applied)?)?
    } else {
        serde_json::Value::Null
    };
    let market = patch["patchKind"] == "market-npc-placement";
    let aligned = market && patch["assets"].as_array().is_some_and(|a| !a.is_empty());
    let repairs = if aligned {
        crate::npc_review::verify_player_changes(
            repo,
            &fs::read(source.join("cq.sql"))?,
            &fs::read(patched.join("cq.sql"))?,
            &patch["playerRelocations"],
        )?
    } else {
        0
    };
    let market_digest = if market {
        let digest = digest(&fs::read(repo.join("tools/server-lab/market-npcs.json"))?);
        if patch["marketPlanSha256"] != digest {
            return Err("Market patch plan identity mismatch".into());
        }
        crate::npc_review::verify_changes(
            repo,
            &fs::read(source.join("cq.sql"))?,
            &fs::read(patched.join("cq.sql"))?,
        )?;
        Some(digest)
    } else {
        None
    };
    if original.keys().ne(target.keys())
        || target != fingerprints(&roundtrip.join("before.tsv"))?
        || target != fingerprints(&roundtrip.join("after.tsv"))?
    {
        return Err("SQL baseline round-trip changed database content or schema".into());
    }
    for (table, before) in &original {
        let after = &target[table];
        if before.0 != after.0
            || before.2 != after.2
            || before.1 != after.1
                && if market {
                    table != "cq_npc" && !(repairs > 0 && table == "cq_user")
                } else {
                    !matches!(table.as_str(), "cq_monstertype" | "cq_action")
                }
        {
            return Err(format!("Unexpected baseline mutation in {table}").into());
        }
    }
    let counts = fs::read_to_string(source.join("counts.tsv"))?;
    let mut count = 0;
    for line in counts.lines() {
        let (table, n) = line.split_once('\t').ok_or("Invalid captured count")?;
        if original.get(table).map(|r| r.0) != Some(n.trim().parse()?) {
            return Err("SQL restore differs from captured native table counts".into());
        }
        count += 1;
    }
    if count != original.len() {
        return Err("Captured native table count mismatch".into());
    }
    let snapshot: serde_json::Value =
        serde_json::from_slice(&fs::read(source.join("snapshot.json"))?)?;
    let inherited = if let Some(path) = args.get(5) {
        if applied.is_file() || original != target {
            return Err("A baseline refresh must preserve every captured table unchanged".into());
        }
        let files = payload(Path::new(path))?;
        let manifest: serde_json::Value = serde_json::from_slice(&files["manifest.json"])?;
        verify_refresh_metadata(
            &manifest,
            &snapshot,
            original.get("cq_npc").ok_or("Missing captured NPC table")?,
        )?;
        Some((files, manifest))
    } else {
        None
    };
    for entry in snapshot["files"]
        .as_array()
        .ok_or("Missing captured file identities")?
    {
        let name = entry["path"].as_str().ok_or("Missing captured file name")?;
        if name.contains(['/', '\\'])
            || name == ".."
            || entry["sha256"] != digest(&fs::read(source.join(name))?)
        {
            return Err("Captured snapshot changed after verification".into());
        }
    }
    let sql = fs::read(roundtrip.join("input.sql"))?;
    if !sql.is_ascii() {
        return Err("Expected canonical ASCII baseline SQL".into());
    }
    let settings: serde_json::Value =
        serde_json::from_slice(&fs::read(source.join("native-lab-settings.json"))?)?;
    if settings["disablePunishment"] != true {
        return Err("Requested native punishment setting missing".into());
    }
    fs::create_dir_all(output)?;
    let mut collision_assets = Vec::new();
    if aligned {
        let frozen_bytes = fs::read(repo.join("private-validation/baselines/5065-original.json"))?;
        let frozen: serde_json::Value = serde_json::from_slice(&frozen_bytes)?;
        if patch["marketMapAlignment"]["frozenCorpusManifestSha256"] != digest(&frozen_bytes) {
            return Err("Market collision corpus binding mismatch".into());
        }
        for asset in patch["assets"]
            .as_array()
            .ok_or("Missing collision assets")?
        {
            let path = asset["path"]
                .as_str()
                .ok_or("Missing collision asset name")?;
            safe_map_path(path)?;
            let frozen_entry = frozen["files"]
                .as_object()
                .ok_or("Missing frozen corpus files")?
                .iter()
                .find(|(p, _)| p.eq_ignore_ascii_case(path))
                .map(|(_, v)| v)
                .ok_or("Collision asset absent from frozen corpus")?;
            let source_file = patched.join("assets").join(path);
            let bytes = fs::read(source_file)?;
            if asset["afterSha256"] != digest(&bytes) || frozen_entry["sha256"] != digest(&bytes) {
                return Err("Market asset differs from tested/frozen bytes".into());
            }
            let file = output.join("assets").join(path);
            fs::create_dir_all(file.parent().ok_or("Missing baseline asset parent")?)?;
            fs::write(file, &bytes)?;
            collision_assets
                .push(serde_json::json!({"path":path,"bytes":bytes.len(),"sha256":digest(&bytes)}));
        }
    }
    if let Some((files, manifest)) = &inherited {
        for asset in manifest["assets"].as_array().into_iter().flatten() {
            let path = asset["path"]
                .as_str()
                .ok_or("Missing retained asset path")?;
            let key = format!("assets/{path}");
            let file = output.join(&key);
            fs::create_dir_all(file.parent().ok_or("Missing retained asset parent")?)?;
            fs::write(file, &files[&key])?;
            collision_assets.push(asset.clone());
        }
    }
    let mut files = serde_json::Map::new();
    for (name, bytes) in [
        ("cq.sql", sql),
        ("Cn_Res.ini", fs::read(source.join("Cn_Res.ini"))?),
        ("StrRes.ini", fs::read(source.join("StrRes.ini"))?),
        (
            "native-lab-settings.json",
            serde_json::to_vec_pretty(&settings)?,
        ),
    ] {
        files.insert(
            name.into(),
            serde_json::json!({"sha256":digest(&bytes),"bytes":bytes.len()}),
        );
        fs::write(output.join(name), bytes)?;
    }
    let mut manifest = serde_json::json!({"schema":1,"serverSha256":snapshot["serverSha256"],"capturedUtc":snapshot["capturedUtc"],"sourceSnapshotSha256":digest(&fs::read(source.join("snapshot.json"))?),"sqlRoundTripVerified":true,"tableCount":target.len(),"preservesPlayerData":true,"files":files,"tables":target,"canonicalMonsterNamesSha256":digest(&fs::read(repo.join("tools/localization/monster-names.json"))?),"marketNpcPositionsSha256":market_digest,"assets":collision_assets,"marketMapAlignment":patch["marketMapAlignment"],"marketMapAlignmentPending":market && !aligned,"playerPositionRepairCount":repairs,"playerPositionRepairPending":false});
    if let Some((files, previous)) = &inherited {
        if previous["canonicalMonsterNamesSha256"] != manifest["canonicalMonsterNamesSha256"] {
            return Err("Review changed monster dictionary before refreshing".into());
        }
        for key in ["marketNpcPositionsSha256", "marketMapAlignment"] {
            manifest[key] = previous[key].clone();
        }
        manifest["refreshedFromManifestSha256"] = digest(&files["manifest.json"]).into();
        manifest["snapshotPreservedWithoutPatches"] = true.into();
    }
    fs::write(
        output.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!(
        "Finalized SQL-first baseline: {} tables round-trip verified; player data preserved",
        original.len()
    );
    Ok(())
}

fn verify_refresh_metadata(
    previous: &serde_json::Value,
    snapshot: &serde_json::Value,
    npc_fingerprint: &(u64, String, String),
) -> Result<()> {
    if previous["marketMapAlignmentPending"] == true
        || previous["playerPositionRepairPending"] == true
        || previous["tables"]["cq_npc"] != serde_json::to_value(npc_fingerprint)?
        || previous["assets"] != snapshot["assets"]
    {
        return Err("Review changed NPC placement or live map overlay before refreshing".into());
    }
    Ok(())
}

pub(crate) use deployment::*;
mod deployment;
#[cfg(test)]
#[path = "tests/server_baseline.rs"]
mod tests;
