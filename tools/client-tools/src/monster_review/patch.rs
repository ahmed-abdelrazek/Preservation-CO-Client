use super::*;
pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}
pub(super) fn sha(bytes: &[u8]) -> String {
    sandbox_net::crypto::digest_hex(Sha256::digest(bytes))
}

/// Correct only supported identities and exact name operands; preserve all links.
pub fn patch(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("patch-monster-names <repo> <snapshot-directory> <new-patch>".into());
    }
    let repo = Path::new(&args[0]);
    let source = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    if output.exists() {
        return Err("Use a new monster patch directory".into());
    }
    let snapshot: serde_json::Value =
        serde_json::from_slice(&fs::read(source.join("snapshot.json"))?)?;
    if snapshot["serverSha256"]
        != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351"
    {
        return Err("Native snapshot server mismatch".into());
    }
    for name in ["monster-details.tsv", "actions.tsv"] {
        let expected = snapshot["files"]
            .as_array()
            .ok_or("Missing snapshot files")?
            .iter()
            .find(|r| r["path"] == name)
            .ok_or("Missing snapshot export hash")?;
        if expected["sha256"] != sha(&fs::read(source.join(name))?) {
            return Err("Native snapshot export hash mismatch".into());
        }
    }
    let reviewed: Vec<Match> = serde_json::from_slice(&fs::read(
        repo.join("tools/localization/monster-names.json"),
    )?)?;
    let live = tsv(&source.join("monster-details.tsv"), 8)?;
    let actions = tsv(&source.join("actions.tsv"), 6)?;
    let mut updates = Vec::new();
    let mut replacements: BTreeMap<Vec<u8>, BTreeSet<String>> = BTreeMap::new();
    for entry in &reviewed {
        let name = entry
            .name
            .as_ref()
            .ok_or("Unresolved row in reviewed dictionary")?;
        if !name.is_ascii()
            || name.len() > 15
            || name.is_empty()
            || name.contains(char::is_whitespace)
            || entry.overlapping_regions == 0
        {
            return Err("Unverified canonical monster name".into());
        }
        let row = live
            .iter()
            .find(|r| r[0].parse::<u32>().ok() == Some(entry.id))
            .ok_or("Reviewed monster missing from live snapshot")?;
        if row[2].parse::<u32>()? != entry.lookface
            || row[3].parse::<u32>()? != entry.level
            || row[4].parse::<u32>()? != entry.life
        {
            return Err(format!("Monster {} identity/stats changed", entry.id).into());
        }
        let old = unhex(&row[1])?;
        if old == name.as_bytes() {
            continue;
        }
        replacements
            .entry(old.clone())
            .or_default()
            .insert(name.clone());
        updates.push((entry, row, old));
    }
    let name_actions = [402u32, 403, 2006, 2007, 2008, 2009];
    let mut ambiguous = BTreeSet::new();
    for (old, names) in &replacements {
        if names.len() > 1
            && actions.iter().any(|r| {
                r[3].parse::<u32>().is_ok_and(|k| name_actions.contains(&k))
                    && unhex(&r[5]).is_ok_and(|p| p.split(|&b| b == b' ').any(|t| t == old))
            })
        {
            ambiguous.insert(old.clone());
        }
    }
    let mut sql = String::from("USE cq;\n");
    let mut before = sql.clone();
    let mut after = sql.clone();
    let mut changes = Vec::new();
    for (entry, row, old) in updates {
        if ambiguous.contains(&old) {
            continue;
        }
        let name = entry.name.as_ref().unwrap();
        let new_hex = hex(name.as_bytes());
        let condition = format!(
            "id={} AND HEX(name)='{}' AND lookface={} AND level={} AND life={}",
            entry.id, row[1], entry.lookface, entry.level, entry.life
        );
        before.push_str(&format!(
            "SELECT COUNT(*) FROM cq_monstertype WHERE {condition};\n"
        ));
        sql.push_str(&format!(
            "UPDATE cq_monstertype SET name=0x{new_hex} WHERE {condition};\n"
        ));
        after.push_str(&format!("SELECT COUNT(*) FROM cq_monstertype WHERE id={} AND HEX(name)='{new_hex}' AND lookface={} AND level={} AND life={};\n",entry.id,entry.lookface,entry.level,entry.life));
        changes.push(serde_json::json!({"table":"cq_monstertype","id":entry.id,"beforeHex":row[1],"after":name,"maps":entry.maps,"evidence":entry.evidence}));
    }
    for row in &actions {
        let kind: u32 = row[3].parse()?;
        if !name_actions.contains(&kind) {
            continue;
        }
        let old = unhex(&row[5])?;
        let mut new = Vec::new();
        for (i, token) in old.split(|&b| b == b' ').enumerate() {
            if i > 0 {
                new.push(b' ');
            }
            if let Some(names) = replacements.get(token).filter(|names| names.len() == 1) {
                new.extend_from_slice(names.first().unwrap().as_bytes());
            } else {
                new.extend_from_slice(token);
            }
        }
        if old == new {
            continue;
        }
        if new.len() > 127 {
            return Err("Corrected monster action exceeds native limit".into());
        }
        let id: u32 = row[0].parse()?;
        let guard = format!(
            "id={id} AND HEX(param)='{}' AND id_next={} AND id_nextfail={} AND type={} AND data={}",
            row[5], row[1], row[2], row[3], row[4]
        );
        before.push_str(&format!("SELECT COUNT(*) FROM cq_action WHERE {guard};\n"));
        sql.push_str(&format!(
            "UPDATE cq_action SET param=0x{} WHERE {guard};\n",
            hex(&new)
        ));
        after.push_str(&format!("SELECT COUNT(*) FROM cq_action WHERE id={id} AND HEX(param)='{}' AND id_next={} AND id_nextfail={} AND type={} AND data={};\n",hex(&new),row[1],row[2],row[3],row[4]));
        changes.push(serde_json::json!({"table":"cq_action","id":id,"beforeHex":row[5],"afterHex":hex(&new),"type":kind,"linksPreserved":true}));
    }
    if changes.is_empty() {
        return Err("No supported name changes to apply".into());
    }
    fs::create_dir_all(output)?;
    for (name, contents) in [
        ("patch.sql", &sql),
        ("preconditions.sql", &before),
        ("postconditions.sql", &after),
    ] {
        fs::write(output.join(name), contents)?;
    }
    fs::write(
        output.join("changes.json"),
        serde_json::to_vec_pretty(&changes)?,
    )?;
    fs::write(
        output.join("ambiguous-names.json"),
        serde_json::to_vec_pretty(&ambiguous.into_iter().map(|b| hex(&b)).collect::<Vec<_>>())?,
    )?;
    fs::write(
        output.join("manifest.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"schema":1,"rows":changes.len(),"checks":changes.len(),"resources":[],"insertedActionIds":[],"patchSha256":sha(sql.as_bytes()),"preconditionsSha256":sha(before.as_bytes()),"postconditionsSha256":sha(after.as_bytes()),"purpose":"5721 spawn-geography verified monster identities"}),
        )?,
    )?;
    println!(
        "Prepared {} exact monster/action name checks; links and stats preserved",
        changes.len()
    );
    Ok(())
}
