use super::*;
pub(super) fn key_rows(bytes: &[u8]) -> Result<BTreeMap<u32, Row>> {
    let mut result = BTreeMap::new();
    for row in catalog(bytes, "cq_npc")? {
        if result.insert(n(&row, "id")?, row).is_some() {
            return Err("Duplicate native NPC identity".into());
        }
    }
    Ok(result)
}
pub(super) fn apply_row(row: &mut Row, change: &Change) -> Result<bool> {
    let current = native(row)?;
    if current.look / 10 != change.before.look / 10 || current.kind != change.before.kind {
        return Err(format!("NPC identity changed: {}", current.id).into());
    }
    if position(&current) == position(&change.after) {
        return Ok(false);
    }
    if position(&current) != position(&change.before) {
        return Err(format!("NPC location changed since review: {}", current.id).into());
    }
    for (key, value) in [
        ("mapid", change.after.map),
        ("cellx", change.after.x),
        ("celly", change.after.y),
    ] {
        row.insert(key.into(), Value::Bytes(value.to_string().into_bytes()));
    }
    Ok(true)
}
pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}
pub(super) fn predicate(row: &Row) -> Result<String> {
    let mut terms = Vec::new();
    for (key, value) in row {
        if !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err("Invalid NPC column".into());
        }
        terms.push(match value {
            Value::Null => format!("`{key}` IS NULL"),
            Value::Bytes(bytes) if matches!(key.as_str(), "name" | "datastr") => {
                format!("HEX(`{key}`)='{}'", hex(bytes))
            }
            Value::Bytes(bytes) => {
                let value = std::str::from_utf8(bytes)?.parse::<i64>()?;
                format!("`{key}`={value}")
            }
        });
    }
    Ok(terms.join(" AND "))
}
pub fn patch(args: &[OsString]) -> Result<()> {
    let (root, source, output) = paths(
        args,
        "patch-market <repo> <verified-snapshot-directory> <new-patch-directory>",
    )?;
    if output.exists() {
        return Err("Use a new Market patch directory".into());
    }
    let (plan, plan_bytes) = load_plan(root)?;
    let dump = read(&source.join("cq.sql"))?;
    let snapshot: serde_json::Value =
        serde_json::from_slice(&read(&source.join("snapshot.json"))?)?;
    let identity = snapshot["files"]
        .as_array()
        .ok_or("Missing snapshot file list")?
        .iter()
        .find(|f| f["path"] == "cq.sql")
        .ok_or("Missing snapshot SQL identity")?;
    if identity["sha256"] != sha(&dump)
        || snapshot["serverSha256"]
            != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351"
    {
        return Err("Native Market snapshot identity mismatch".into());
    }
    let rows = key_rows(&dump)?;
    let mut before_sql = String::from("USE cq;\n");
    let mut after_sql = before_sql.clone();
    let mut sql = before_sql.clone();
    let mut changes = Vec::new();
    for entry in &plan.entries {
        let before = rows
            .get(&entry.before.id)
            .ok_or("Reviewed NPC is missing")?;
        let mut after = before.clone();
        let changed = apply_row(&mut after, entry)?;
        before_sql += &format!(
            "SELECT COUNT(*) FROM cq_npc WHERE {};\n",
            predicate(before)?
        );
        after_sql += &format!(
            "SELECT COUNT(*) FROM cq_npc WHERE {};\n",
            predicate(&after)?
        );
        if changed {
            sql += &format!(
                "UPDATE cq_npc SET mapid={},cellx={},celly={} WHERE {};\n",
                entry.after.map,
                entry.after.x,
                entry.after.y,
                predicate(before)?
            );
            changes.push(serde_json::json!({"id":entry.before.id,"before":native(before)?,"after":native(&after)?,"evidence":entry.evidence}));
        }
    }
    fs::create_dir(output)?;
    for (name, bytes) in [
        ("preconditions.sql", before_sql.as_bytes()),
        ("postconditions.sql", after_sql.as_bytes()),
        ("patch.sql", sql.as_bytes()),
    ] {
        fs::write(output.join(name), bytes)?;
    }
    fs::write(
        output.join("changes.json"),
        serde_json::to_vec_pretty(&changes)?,
    )?;
    fs::write(
        output.join("manifest.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"schema":1,"patchKind":"market-npc-placement","rows":changes.len(),"checks":plan.entries.len(),"resources":[],"insertedActionIds":[],"patchSha256":sha(sql.as_bytes()),"preconditionsSha256":sha(before_sql.as_bytes()),"postconditionsSha256":sha(after_sql.as_bytes()),"marketPlanSha256":sha(&plan_bytes)}),
        )?,
    )?;
    println!(
        "Market patch: {} coordinate/map changes; {} full-row checks; NPC scripts, models and player data retained",
        changes.len(),
        plan.entries.len()
    );
    Ok(())
}
pub(crate) fn verify_changes(root: &Path, original: &[u8], after: &[u8]) -> Result<()> {
    let (plan, _) = load_plan(root)?;
    let mut expected = key_rows(original)?;
    for entry in &plan.entries {
        apply_row(
            expected
                .get_mut(&entry.before.id)
                .ok_or("Missing reviewed NPC")?,
            entry,
        )?;
    }
    if expected != key_rows(after)? {
        return Err("NPC patch changed unsupported rows or non-placement fields".into());
    }
    Ok(())
}
pub fn check_maps(args: &[OsString]) -> Result<()> {
    let (root, source, output) = paths(
        args,
        "check-market-maps <repo> <plan-json> <new-private-report.json>",
    )?;
    if output.exists() {
        return Err("Use a new Market map report".into());
    }
    let (plan, canonical) = load_plan(root)?;
    if read(source)? != canonical {
        return Err("Check the canonical reviewed Market plan".into());
    }
    let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
    let catalog = sandbox_data::map::GameMapCatalog::parse(&assets.read("ini/GameMap.dat")?)?;
    let server_bytes =
        read(&root.join("references/conquer/TQServer/GameServer/map/map/street.DMap"))?;
    let server_market = sandbox_data::map::DMap::parse(&server_bytes)?;
    let mut maps = BTreeMap::new();
    let mut results = Vec::new();
    for entry in &plan.entries {
        let target = &entry.after;
        if let std::collections::btree_map::Entry::Vacant(slot) = maps.entry(target.map) {
            let record = catalog
                .get(target.map)
                .ok_or("Reviewed map absent from original client")?;
            slot.insert(sandbox_data::map::DMap::parse(
                &assets.read(record.dmap_path.as_str())?,
            )?);
        }
        let map = &maps[&target.map];
        let cell = map
            .cell(target.x, target.y)
            .ok_or("Reviewed NPC outside original map dimensions")?;
        let adjacent = (target.x.saturating_sub(2)..=target.x.saturating_add(2)).any(|x| {
            (target.y.saturating_sub(2)..=target.y.saturating_add(2))
                .any(|y| map.cell(x, y).is_some_and(|c| c.access == 0))
        });
        let server_cell = if target.map == 1036 {
            server_market.cell(target.x, target.y)
        } else {
            None
        };
        results.push(serde_json::json!({"id":target.id,"map":target.map,"x":target.x,"y":target.y,"width":map.width,"height":map.height,"cellAccess":cell.access,"nearbyWalkableCell":adjacent,"serverMarketAccess":server_cell.map(|c|c.access)}));
    }
    let market = &maps[&1036];
    let overlap_width = market.width.min(server_market.width);
    let overlap_height = market.height.min(server_market.height);
    let (mut different_cells, mut different_walkability) = (0u64, 0u64);
    for y in 0..overlap_height {
        for x in 0..overlap_width {
            let a = market.cell(x, y).ok_or("Missing client overlap cell")?;
            let b = server_market
                .cell(x, y)
                .ok_or("Missing server overlap cell")?;
            different_cells += u64::from(a != b);
            different_walkability += u64::from((a.access == 0) != (b.access == 0));
        }
    }
    let comparison = serde_json::json!({"clientDimensions":[market.width,market.height],"serverDimensions":[server_market.width,server_market.height],"comparedOverlapDimensions":[overlap_width,overlap_height],"differentOverlapCells":different_cells,"differentOverlapWalkability":different_walkability,"serverDMapSha256":sha(&server_bytes)});
    fs::write(
        output,
        serde_json::to_vec_pretty(
            &serde_json::json!({"placements":results,"marketCollisionComparison":comparison}),
        )?,
    )?;
    println!(
        "Verified {} reviewed placements inside {} original maps; walkability is reported separately",
        results.len(),
        maps.len()
    );
    Ok(())
}
pub fn check_spawns(args: &[OsString]) -> Result<()> {
    let (root, source, output) = paths(
        args,
        "check-market-spawns <repo> <snapshot-directory> <new-private-report.json>",
    )?;
    if output.exists() {
        return Err("Use a new spawn report".into());
    }
    let sql = read(&source.join("cq.sql"))?;
    let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
    let catalog = sandbox_data::map::GameMapCatalog::parse(&assets.read("ini/GameMap.dat")?)?;
    let record = catalog.get(1036).ok_or("Market map missing")?;
    let map = sandbox_data::map::DMap::parse(&assets.read(record.dmap_path.as_str())?)?;
    let mut players = Vec::new();
    for row in catalog_rows(&sql)? {
        if n(&row, "recordmap_id")? == 1036 {
            let x = n(&row, "recordx")?;
            let y = n(&row, "recordy")?;
            players.push(serde_json::json!({"id":n(&row,"id")?,"x":x,"y":y,"walkableInOriginalMarket":map.cell(x,y).is_some_and(|c|c.access==0)}));
        }
    }
    fs::write(output, serde_json::to_vec_pretty(&players)?)?;
    println!(
        "Checked {} saved Market player positions without modifying characters",
        players.len()
    );
    Ok(())
}
