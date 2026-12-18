use super::*;
pub fn build(args: &[OsString]) -> Result<()> {
    build_mode(args, false)
}
pub fn events(args: &[OsString]) -> Result<()> {
    build_mode(args, true)
}
pub(super) fn build_mode(args: &[OsString], events_only: bool) -> Result<()> {
    if args.len() != if events_only { 4 } else { 3 } {
        return Err(
            "usage: build-server-english <repo> <plan> <new-patch>; events requires <repo> <plan> <applied-patch> <new-patch>".into(),
        );
    }
    let root = Path::new(&args[0]);
    let directory = Path::new(&args[1]);
    let output = Path::new(&args[if events_only { 3 } else { 2 }]);
    let applied: BTreeSet<u32> = if events_only {
        let changes: Vec<Change> =
            serde_json::from_slice(&fs::read(Path::new(&args[2]).join("changes.json"))?)?;
        changes
            .into_iter()
            .filter(|c| c.table == "cq_action")
            .map(|c| c.id)
            .collect()
    } else {
        BTreeSet::new()
    };
    if output.exists() {
        return Err("English patch output must be new".into());
    }
    let plan: Plan = serde_json::from_slice(&fs::read(directory.join("plan.json"))?)?;
    if plan.schema != 1 {
        return Err("Unsupported translation plan".into());
    }
    for row in &plan.rows {
        if !matches!(
            row.table.as_str(),
            "cq_action" | "cq_npc" | "cq_dynanpc" | "cq_monstertype"
        ) || row.fields.len()
            != if row.table == "cq_action" {
                4
            } else if row.table == "cq_npc" {
                2
            } else {
                1
            }
            || decode(&unhex(&row.hex)?)? != row.text
        {
            return Err("Invalid or modified translation plan row".into());
        }
        if row.table == "cq_action"
            && row.fields[..3]
                .iter()
                .any(|v| *v < 0 || *v > i32::MAX as i64)
        {
            return Err("Native action field exceeds signed range".into());
        }
    }
    if plan.resources.len() != 2
        || plan.resources.iter().any(|r| {
            !matches!(r.name.as_str(), "Cn_Res.ini" | "StrRes.ini")
                || r.sha256.len() != 64
                || unhex(&r.sha256).is_err()
        })
    {
        return Err("Invalid resource plan".into());
    }
    let mut translations: BTreeMap<String, String> =
        serde_json::from_slice(&fs::read(directory.join("translations.json"))?)?;
    let overrides = root.join("tools/localization/english-overrides.json");
    if overrides.exists() {
        translations.extend(serde_json::from_slice::<BTreeMap<String, String>>(
            &fs::read(overrides)?,
        )?);
    }
    let reviewed_file = root.join("tools/localization/monster-names.json");
    let reviewed: Vec<crate::monster_review::Match> = if reviewed_file.exists() {
        serde_json::from_slice(&fs::read(reviewed_file)?)?
    } else {
        Vec::new()
    };
    let mut monster_names = BTreeMap::new();
    let mut source_names: BTreeMap<String, std::collections::BTreeSet<String>> = BTreeMap::new();
    for entry in &reviewed {
        let name = entry
            .name
            .as_ref()
            .ok_or("Unresolved reviewed monster name")?;
        if !name.is_ascii()
            || name.is_empty()
            || name.len() > 15
            || name.contains(char::is_whitespace)
            || entry.overlapping_regions == 0
        {
            return Err("Invalid reviewed monster identity".into());
        }
        if let Some(row) = plan
            .rows
            .iter()
            .find(|r| r.table == "cq_monstertype" && r.id == entry.id)
        {
            if row.text != entry.original_name || row.fields[0] as u32 != entry.lookface {
                return Err(format!(
                    "Reviewed monster {} does not match the original input",
                    entry.id
                )
                .into());
            }
            if monster_names.insert(entry.id, name.clone()).is_some() {
                return Err("Duplicate reviewed monster ID".into());
            }
            source_names
                .entry(entry.original_name.clone())
                .or_default()
                .insert(name.clone());
        }
    }
    let client_resource_bytes = fs::read(root.join("assets/5065/ini/StrRes.ini"))?;
    let client_resources = decode(&client_resource_bytes)?
        .lines()
        .filter_map(|line| {
            line.split_once('=')
                .filter(|(_, value)| value.is_ascii())
                .map(|(key, value)| (key.to_owned(), value.to_owned()))
        })
        .collect::<BTreeMap<_, _>>();
    let resource_overrides =
        fs::read_to_string(root.join("tools/localization/system-english.ini"))?
            .lines()
            .filter_map(|line| {
                line.split_once('=')
                    .map(|(key, value)| (key.to_owned(), value.to_owned()))
            })
            .collect::<BTreeMap<_, _>>();
    let mut names = BTreeMap::new();
    let mut used = BTreeMap::new();
    for row in plan
        .rows
        .iter()
        .filter(|r| r.table != "cq_action" && !r.text.chars().any(is_cjk))
    {
        used.insert(row.text.clone(), row.text.clone());
    }
    for (source, labels) in &source_names {
        if labels.len() == 1 {
            let name = labels.first().unwrap();
            names.insert(source.clone(), name.clone());
            used.insert(name.clone(), source.clone());
        } else if plan.rows.iter().any(|r| {
            r.table == "cq_action"
                && matches!(r.fields[2], 402 | 403 | 2006 | 2007 | 2008 | 2009)
                && r.text.split(' ').any(|token| token == source)
        }) {
            return Err(
                format!("Ambiguous reviewed monster has a name-bound action: {source}").into(),
            );
        }
    }
    for row in plan
        .rows
        .iter()
        .filter(|r| r.table != "cq_action" && r.text.chars().any(is_cjk))
    {
        if names.contains_key(&row.text) {
            continue;
        }
        let translated = translate(&row.text, &translations)?;
        // A model/TypeID can be shared by unrelated monsters; it is not identity.
        let mut name = short_name(&translated);
        if used.get(&name).is_some_and(|old| old != &row.text) {
            let base = name.clone();
            let mut suffix = 2;
            loop {
                let ending = suffix.to_string();
                name = format!("{}{}", &base[..base.len().min(15 - ending.len())], ending);
                if !used.contains_key(&name) {
                    break;
                }
                suffix += 1;
            }
        }
        used.insert(name.clone(), row.text.clone());
        names.insert(row.text.clone(), name);
    }
    let entity_file = root.join("tools/localization/entity-english.json");
    let entities: BTreeMap<String, String> = if entity_file.exists() {
        serde_json::from_slice(&fs::read(entity_file)?)?
    } else {
        BTreeMap::new()
    };
    for (source, english) in &entities {
        if !source.chars().any(is_cjk)
            || !english.is_ascii()
            || english.is_empty()
            || english.len() > 15
            || english.contains(char::is_whitespace)
        {
            return Err("Invalid reviewed entity name".into());
        }
        names
            .entry(source.clone())
            .or_insert_with(|| english.clone());
    }
    let mut sql = String::from("USE cq;\n");
    let mut checks = String::from("USE cq;\n");
    let mut after_checks = String::from("USE cq;\n");
    let mut changes = Vec::new();
    let mut inserted = Vec::new();
    let mut next_id = plan
        .rows
        .iter()
        .filter(|r| r.table == "cq_action")
        .map(|r| r.id)
        .max()
        .unwrap_or(0)
        .checked_add(1000)
        .ok_or("Action ID overflow")?;
    let mut skipped = Vec::new();
    for row in &plan.rows {
        let action = row.table == "cq_action";
        if events_only && applied.contains(&row.id) {
            continue;
        }
        if events_only
            && (!action
                || !matches!(row.fields[2], 402 | 403 | 2006 | 2007 | 2008 | 2009)
                || !row
                    .text
                    .split(' ')
                    .any(|token| entities.contains_key(token)))
        {
            continue;
        }
        let (new, chained) = if action {
            let kind = row.fields[2];
            if !row.text.chars().any(is_cjk) {
                continue;
            }
            if visible_action(kind) {
                let (prefix, text, suffix) = body(row)?;
                let english = translate(&text, &translations)?;
                let value = if matches!(kind, 102 | 103 | 120 | 498) {
                    english.replace(' ', "~")
                } else {
                    english
                };
                let value = format!("{prefix}{value}{suffix}");
                if value.len() > 127 {
                    if !matches!(kind, 101 | 125 | 303 | 1010 | 1022 | 1101) {
                        return Err(
                            format!("Review overlong option/label {}: {value}", row.id).into()
                        );
                    }
                    let split = chunks(&value, 127)
                        .map_err(|error| format!("Action {}: {error}: {value}", row.id))?;
                    (split[0].clone(), split[1..].to_vec())
                } else {
                    (value, Vec::new())
                }
            } else {
                let new = row
                    .text
                    .split(' ')
                    .map(|token| names.get(token).map(String::as_str).unwrap_or(token))
                    .collect::<Vec<_>>()
                    .join(" ");
                if new == row.text || !matches!(kind, 402 | 403 | 2006 | 2007 | 2008 | 2009) {
                    skipped.push((row.id, kind, row.text.clone()));
                    continue;
                }
                (new, Vec::new())
            }
        } else {
            let Some(name) = (if row.table == "cq_monstertype" {
                monster_names.get(&row.id)
            } else {
                None
            })
            .or_else(|| names.get(&row.text)) else {
                continue;
            };
            (name.clone(), Vec::new())
        };
        if !new.is_ascii() || new.len() > if action { 127 } else { 15 } {
            return Err(format!("Unsafe localized field {}:{}", row.table, row.id).into());
        }
        let column = if action { "param" } else { "name" };
        let extra = if action {
            format!(
                " AND id_next={} AND id_nextfail={} AND type={} AND data={}",
                row.fields[0], row.fields[1], row.fields[2], row.fields[3]
            )
        } else {
            format!(" AND lookface={}", row.fields[0])
        };
        let condition = format!("id={} AND HEX({column})='{}'{extra}", row.id, row.hex);
        checks.push_str(&format!(
            "SELECT COUNT(*) FROM {} WHERE {condition};\n",
            row.table
        ));
        let link = if chained.is_empty() {
            String::new()
        } else {
            format!(",id_next={next_id}")
        };
        sql.push_str(&format!(
            "UPDATE {} SET {column}=0x{}{link} WHERE {condition};\n",
            row.table,
            hex(new.as_bytes())
        ));
        after_checks.push_str(&format!(
            "SELECT COUNT(*) FROM {} WHERE id={} AND HEX({column})='{}'{};\n",
            row.table,
            row.id,
            hex(new.as_bytes()),
            if chained.is_empty() {
                String::new()
            } else {
                format!(" AND id_next={next_id}")
            }
        ));
        for (index, part) in chained.iter().enumerate() {
            if next_id >= i32::MAX as u32 {
                return Err("Action ID exceeds native signed range".into());
            }
            checks.push_str(&format!(
                "SELECT IF(COUNT(*)=0,1,0) FROM cq_action WHERE id={next_id};\n"
            ));
            let next = if index + 1 == chained.len() {
                row.fields[0] as u32
            } else {
                next_id + 1
            };
            sql.push_str(&format!("INSERT INTO cq_action (id,id_next,id_nextfail,type,data,param) VALUES ({next_id},{next},{},{},{},0x{});\n",row.fields[1],row.fields[2],row.fields[3],hex(part.as_bytes())));
            after_checks.push_str(&format!("SELECT COUNT(*) FROM cq_action WHERE id={next_id} AND id_next={next} AND HEX(param)='{}';\n",hex(part.as_bytes())));
            inserted.push(next_id);
            next_id += 1;
        }
        changes.push(Change {
            table: row.table.clone(),
            id: row.id,
            before: row.text.clone(),
            after: new,
        });
    }
    // Validate every output before creating the patch directory.
    let mut resource_outputs = Vec::new();
    let mut resources = Vec::new();
    for resource in plan.resources.iter().filter(|_| !events_only) {
        let mut lines = Vec::new();
        for line in resource.text.lines() {
            if let Some((key, value)) = line.split_once('=') {
                // These values are native sentinels, compared against stored data, not prose.
                let internal = matches!(
                    key,
                    "NOMATE_NAME" | "TITILE_NONE" | "SYNNAME_NONE" | "ACTIONSTR_NONE"
                );
                let client_english = client_resources
                    .get(key)
                    .filter(|english| format_codes(value) == format_codes(english));
                let english = if internal {
                    value.into()
                } else if resource.name == "Cn_Res.ini" && resource_overrides.contains_key(key) {
                    resource_overrides[key].clone()
                } else if let Some(english) =
                    client_english.filter(|_| resource.name == "StrRes.ini")
                {
                    english.clone()
                } else if value.chars().any(is_cjk) {
                    translate(value, &translations)?
                } else {
                    value.into()
                };
                if format_codes(value) != format_codes(&english) {
                    return Err(format!(
                        "Formatting codes changed in {}:{key}: {:?} -> {:?}",
                        resource.name,
                        format_codes(value),
                        format_codes(&english)
                    )
                    .into());
                }
                lines.push(format!("{key}={}", english));
            } else {
                lines.push(line.into());
            }
        }
        let text = lines.join("\r\n") + "\r\n";
        let (bytes, _, errors) = GBK.encode(&text);
        if errors {
            return Err("Unencodable English resource".into());
        }
        resources.push(serde_json::json!({"name":resource.name,"beforeSha256":resource.sha256,"afterSha256":sandbox_net::crypto::digest_hex(Sha256::digest(&bytes))}));
        resource_outputs.push((resource.name.clone(), bytes.into_owned()));
    }
    fs::create_dir_all(output)?;
    for (name, text) in resource_outputs {
        fs::write(output.join(name), text)?;
    }
    fs::write(output.join("patch.sql"), sql.as_bytes())?;
    fs::write(output.join("preconditions.sql"), checks.as_bytes())?;
    fs::write(output.join("postconditions.sql"), after_checks.as_bytes())?;
    fs::write(
        output.join("changes.json"),
        serde_json::to_vec_pretty(&changes)?,
    )?;
    fs::write(
        output.join("names.json"),
        serde_json::to_vec_pretty(&names)?,
    )?;
    fs::write(
        output.join("untranslated-logic.json"),
        serde_json::to_vec_pretty(&skipped)?,
    )?;
    let manifest = serde_json::json!({"schema":1,"rows":changes.len(),"insertedActionIds":inserted,"checks":checks.lines().count()-1,"resources":resources,"patchSha256":sandbox_net::crypto::digest_hex(Sha256::digest(sql.as_bytes())),"preconditionsSha256":sandbox_net::crypto::digest_hex(Sha256::digest(checks.as_bytes())),"postconditionsSha256":sandbox_net::crypto::digest_hex(Sha256::digest(after_checks.as_bytes()))});
    fs::write(
        output.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    println!(
        "English patch: {} guarded changes, {} continuation actions; {} non-display logic rows retained for review.",
        changes.len(),
        inserted.len(),
        skipped.len()
    );
    Ok(())
}
