//! Offline comparison. Only explicit display columns can become proposals.
use super::*;
use crate::npc_review::{Row as Record, catalog, n, text};
use std::io::{BufRead, BufReader};
pub(crate) mod behavior;

fn read_tables(path: &Path) -> Result<Vec<u8>> {
    let mut sql = Vec::new();
    let mut schema = false;
    let tables = [
        "cq_action",
        "cq_npc",
        "cq_monstertype",
        "cq_generator",
        "cq_dynanpc",
        "cq_task",
    ];
    let prefixes = tables.map(|t| {
        (
            format!("CREATE TABLE `{t}` "),
            format!("INSERT INTO `{t}` VALUES "),
        )
    });
    for line in BufReader::new(fs::File::open(path)?).split(b'\n') {
        let line = line?;
        if prefixes
            .iter()
            .any(|(create, _)| line.starts_with(create.as_bytes()))
        {
            schema = true;
        }
        if schema
            || prefixes
                .iter()
                .any(|(_, insert)| line.starts_with(insert.as_bytes()))
        {
            sql.extend_from_slice(&line);
            sql.push(b'\n');
        }
        if line.starts_with(b")") {
            schema = false;
        }
    }
    Ok(sql)
}

#[derive(Serialize, Deserialize, Debug)]
struct Candidate {
    source: String,
    key: String,
    english_id: String,
    old: String,
    new: String,
    evidence: String,
}

fn printable(s: &str) -> bool {
    s.len() <= 1024
        && s.bytes().all(|b| (32..127).contains(&b))
        && s.bytes().any(|b| b.is_ascii_alphabetic())
}

fn number_tokens(s: &str) -> Vec<&str> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .collect()
}

fn action_parts(kind: u32, s: &str) -> Option<(&str, &str, &str)> {
    match kind {
        102 | 120 | 498 => {
            let (label, link) = s.rsplit_once(' ')?;
            link.parse::<u32>().ok()?;
            Some(("", label, &s[label.len()..]))
        }
        103 => {
            let mut parts = s.splitn(3, ' ');
            parts.next()?.parse::<u32>().ok()?;
            parts.next()?.parse::<u32>().ok()?;
            let label = parts.next()?;
            Some((&s[..s.len() - label.len()], label, ""))
        }
        101 | 1010 | 1022 => Some(("", s, "")),
        _ => None,
    }
}

fn action_match(a: &Record, b: &Record) -> Option<String> {
    let k = n(a, "type").ok()?;
    if !["type", "id_next", "id_nextfail", "data"]
        .iter()
        .all(|key| a[*key] == b[*key] || (n(a, key).is_ok() && n(a, key).ok() == n(b, key).ok()))
    {
        return None;
    }
    let old = text(&a["param"]);
    let new = text(&b["param"]);
    let (p, body, s) = action_parts(k, &old)?;
    let (prefix, label, suffix) = action_parts(k, &new)?;
    if !printable(label)
        || p != prefix
        || s != suffix
        || format_codes(body) != format_codes(label)
        || number_tokens(body) != number_tokens(label)
    {
        return None;
    }
    let label = if matches!(k, 102 | 120 | 498) {
        label.replace(' ', "~")
    } else {
        label.to_string()
    };
    let after = format!("{p}{label}{s}");
    (after.len() <= 127).then_some(after)
}

fn same(a: &Record, b: &Record, keys: &[&str]) -> bool {
    keys.iter()
        .all(|key| n(a, key).is_ok_and(|v| n(b, key).ok() == Some(v)))
}
fn resources(bytes: &[u8]) -> BTreeMap<String, String> {
    let mut lines = BTreeMap::new();
    let mut duplicates = BTreeSet::new();
    for line in bytes.split(|b| *b == b'\n') {
        let line = String::from_utf8_lossy(line.strip_suffix(b"\r").unwrap_or(line));
        if let Some((k, v)) = line.split_once('=')
            && (k.starts_with("STR_") || k.parse::<u32>().is_ok())
            && lines.insert(k.to_string(), v.to_string()).is_some()
        {
            duplicates.insert(k.to_string());
        }
    }
    lines.retain(|k, _| !duplicates.contains(k));
    lines
}
pub fn run(args: &[OsString]) -> Result<()> {
    let [base, reference, out] = args else {
        return Err("Expected baseline, EnServer and output".into());
    };
    let base = Path::new(base);
    let reference = Path::new(reference);
    let out = Path::new(out);
    let old = read_tables(&base.join("cq.sql"))?;
    let new = read_tables(&reference.join("zf.sql"))?;
    let spawns = |bytes: &[u8]| -> Result<BTreeMap<u32, Vec<Record>>> {
        let mut map = BTreeMap::<u32, Vec<Record>>::new();
        for row in catalog(bytes, "cq_generator")? {
            map.entry(n(&row, "npctype")?).or_default().push(row);
        }
        Ok(map)
    };
    let left = spawns(&old)?;
    let right = spawns(&new)?;
    let mut candidates = Vec::new();
    let mut stats = BTreeMap::new();
    for table in ["cq_npc", "cq_dynanpc", "cq_monstertype", "cq_action"] {
        let local = catalog(&old, table)?;
        let english = catalog(&new, table)?;
        let mut index = BTreeMap::new();
        for r in &english {
            if index.insert(n(r, "id")?, r).is_some() {
                return Err(format!("Duplicate {table} identity").into());
            }
        }
        let mut overlap = 0;
        let mut matched = 0;
        let start = candidates.len();
        for a in &local {
            let id = n(a, "id")?;
            let by_id = index.get(&id).copied();
            overlap += usize::from(by_id.is_some());
            let npc_fields = ["type", "lookface", "mapid", "cellx", "celly"];
            let b = if table == "cq_npc" && !by_id.is_some_and(|r| same(a, r, &npc_fields)) {
                let mut rows = english.iter().filter(|r| same(a, r, &npc_fields));
                let Some(row) = rows.next() else { continue };
                if rows.next().is_some()
                    || local.iter().filter(|r| same(a, r, &npc_fields)).count() != 1
                {
                    continue;
                }
                row
            } else if let Some(r) = by_id {
                r
            } else {
                continue;
            };
            let (column, after, evidence) = match table {
                "cq_action" => {
                    let Some(after) = action_match(a, b) else {
                        continue;
                    };
                    (
                        "param",
                        after,
                        format!(
                            "type {} next {} fail {} data {}",
                            n(a, "type")?,
                            n(a, "id_next")?,
                            n(a, "id_nextfail")?,
                            text(&a["data"])
                        ),
                    )
                }
                "cq_monstertype" if same(a, b, &["type", "lookface", "level", "life"]) => {
                    let geo = match (left.get(&id), right.get(&id)) {
                        (Some(l), Some(r))
                            if l.iter().any(|x| {
                                r.iter().any(|y| {
                                    same(
                                        x,
                                        y,
                                        &["mapid", "bound_x", "bound_y", "bound_cx", "bound_cy"],
                                    )
                                })
                            }) =>
                        {
                            "same spawn"
                        }
                        (Some(l), Some(r))
                            if l.iter().any(|x| r.iter().any(|y| same(x, y, &["mapid"]))) =>
                        {
                            "same map"
                        }
                        (Some(_), Some(_)) => "different maps",
                        _ => "incomplete spawn data",
                    };
                    (
                        "name",
                        text(&b["name"]),
                        format!("same type, appearance, level, HP; {geo}"),
                    )
                }
                "cq_npc" | "cq_dynanpc"
                    if same(a, b, &["type", "lookface", "mapid", "cellx", "celly"]) =>
                {
                    (
                        "name",
                        text(&b["name"]),
                        format!(
                            "map {} at {},{} type {} appearance {}",
                            n(a, "mapid")?,
                            n(a, "cellx")?,
                            n(a, "celly")?,
                            n(a, "type")?,
                            n(a, "lookface")?
                        ),
                    )
                }
                _ => continue,
            };
            let before = text(&a[column]);
            if !printable(&after) || !printable(&before) || column == "name" && after.len() > 15 {
                continue;
            }
            matched += 1;
            if after != before {
                candidates.push(Candidate {
                    source: table.into(),
                    key: id.to_string(),
                    english_id: n(b, "id")?.to_string(),
                    old: before,
                    new: after,
                    evidence,
                });
            }
        }
        stats.insert(table,serde_json::json!({"baseline":local.len(),"english":english.len(),"shared_ids":overlap,"compatible":matched,"different":candidates.len()-start}));
    }
    for (name, source) in [("Cn_Res.ini", "En_Res.ini"), ("StrRes.ini", "StrRes.ini")] {
        let a = resources(&fs::read(base.join(name))?);
        let b = resources(&fs::read(reference.join("GameServer/ini").join(source))?);
        let mut matched = 0;
        let start = candidates.len();
        for (key, old) in &a {
            if let Some(new) = b.get(key)
                && printable(old)
                && printable(new)
                && format_codes(new) == format_codes(old)
                && number_tokens(new) == number_tokens(old)
            {
                matched += 1;
                if old != new {
                    candidates.push(Candidate {
                        source: name.into(),
                        key: key.clone(),
                        english_id: key.clone(),
                        old: old.clone(),
                        new: new.clone(),
                        evidence: source.into(),
                    });
                }
            }
        }
        stats.insert(name,serde_json::json!({"baseline":a.len(),"english":b.len(),"compatible":matched,"different":candidates.len()-start}));
    }
    fs::create_dir(out)?;
    let report = serde_json::to_vec_pretty(&candidates)?;
    fs::write(out.join("candidates.json"), &report)?;
    if sandbox_net::crypto::digest_hex(Sha256::digest(&report)) == REVIEWED
        && sandbox_net::crypto::digest_hex(Sha256::digest(fs::read(base.join("cq.sql"))?)) == BASE
    {
        write_patch(base, out, &candidates)?;
    } else {
        println!("Unreviewed comparison. No patch generated.");
    }
    fs::write(out.join("stats.json"), serde_json::to_vec_pretty(&stats)?)?;
    println!("{}", serde_json::to_string(&stats)?);
    Ok(())
}

// Pin the complete old/new comparison as well as the local scripts. An ID
// allowlist alone would approve unrelated text from a different server pack.
const REVIEWED: &str = "489b96ce6375795c27c668665739ef680123b151ea60d3ed0c2503b72d91536a";
const BASE: &str = "4645ce754f52550b4ab141c5426372da1591113462b0caabd56bf0b1b4fbb265";
fn approved(c: &Candidate) -> bool {
    let id = c.key.parse::<u32>().unwrap_or_default();
    match c.source.as_str() {
        "cq_npc" => {
            matches!(id,8|41|50..=80|100..=122|150..=180|925..=933|935..=940|942..=945|3836|4356|4358|4359|10003|10012|10019|10020|10023|10027|10028|10064)
        }
        "cq_dynanpc" => id == 810,
        "cq_monstertype" => {
            matches!(id,100|102|103|110..=112|120..=122|124|126|127|3025..=3029|3035|3320|3562|3579|3582|3583|3585|3586|3636|3637|3640..=3643|3706..=3708|4032|4033|4035|9001..=9003|9005..=9008|9010..=9013|9015..=9018|9020..=9023|9025..=9027)
        }
        "cq_action" => {
            matches!(id,150011..=150032|402961..=402992|5001102..=5001191|5005011..=5005013|5005015|5005016|5005032..=5005036|5005051|5005052|5005054|5005056|5005057|5005071|5005072|5005074|5005076|5005091|5005202|5005212|5005220|5005232|5030107..=5030213|7401822|7401827|7609602|7609702)
        }
        "StrRes.ini" => matches!(id, 100107 | 100108 | 10420..=10423 | 11005),
        "Cn_Res.ini" => matches!(
            c.key.as_str(),
            "STR_ALLY_FULL"
                | "STR_APPLICANT_NOT_FOUND"
                | "STR_BUY_ITEM"
                | "STR_CANCEL_WANTED"
                | "STR_CANT_STORAGE"
                | "STR_CAN_STAND"
                | "STR_CONNECTION_OFF"
                | "STR_COPPER_ORE"
                | "STR_DIE"
                | "STR_DIE_STOP_ATTACK"
                | "STR_DRAGONBALL"
                | "STR_FAR_CANNOT_PICK"
                | "STR_FORBIDDEN_GUILD_NAME"
                | "STR_FREE_PK_MODE"
                | "STR_FULLBAG_NO_MORE"
                | "STR_FULL_CANNOT_PICK"
                | "STR_GODBLESS_HINT"
                | "STR_GOLD_ORE"
                | "STR_GUILD_INEXIST"
                | "STR_INVALID_CHARACTER"
                | "STR_MAKE_FRIEND"
                | "STR_METEOR"
                | "STR_NEED_PICK"
                | "STR_NOT_AUTHORIZED"
                | "STR_NOT_DISCARDABLE"
                | "STR_NOT_ENOUGH_LEV"
                | "STR_NOT_FOR_TRADE"
                | "STR_NOT_HERE"
                | "STR_NOT_PK_MODE"
                | "STR_NOT_SALEABLE"
                | "STR_NO_CAPTAIN_CLOSE"
                | "STR_NO_MINE"
                | "STR_NO_TRADE_TARGET"
                | "STR_REPAIR_FAILED"
                | "STR_REPAIR_THEN_IMPROVE"
                | "STR_REPAIR_THEN_UPGRADE"
                | "STR_SILVER_ORE"
                | "STR_SYNDICATE_DESTROY_s"
                | "STR_SYN_WAR_START"
                | "STR_TARGET_OFFLINE"
                | "STR_TARGET_TRADING"
                | "STR_TEAMMATE_CANNOT_CREATE"
                | "STR_TEAM_CLOSED"
                | "STR_TEAM_EXPERIENCE"
                | "STR_TRADE_BUDDY_REFUSE"
                | "STR_TRADE_FAIL"
                | "STR_TRADING_REQEST_SENT"
                | "STR_UNABLE_USE_ITEM"
                | "STR_UPGRADE_NOMORE"
                | "STR_YOUR_BAG_FULL"
        ),
        _ => false,
    }
}

fn write_patch(base: &Path, out: &Path, rows: &[Candidate]) -> Result<()> {
    let changes: Vec<_> = rows.iter().filter(|r| approved(r)).collect();
    export_patch(base, out, &changes, BASE, REVIEWED)
}

fn export_patch(
    base: &Path,
    out: &Path,
    changes: &[&Candidate],
    baseline: &str,
    comparison: &str,
) -> Result<()> {
    let mut pre = String::from("USE cq;\n");
    let mut post = pre.clone();
    let mut sql = pre.clone();
    let mut undo = pre.clone();
    for r in changes.iter().filter(|r| r.source.starts_with("cq_")) {
        let col = if r.source == "cq_action" {
            "param"
        } else {
            "name"
        };
        let old = hex(r.old.as_bytes());
        let new = hex(r.new.as_bytes());
        let filter = format!("{} WHERE id={} AND HEX({col})", r.source, r.key);
        pre.push_str(&format!("SELECT COUNT(*) FROM {filter}='{old}';\n"));
        post.push_str(&format!("SELECT COUNT(*) FROM {filter}='{new}';\n"));
        let update = |a: &str, b: &str| {
            format!(
                "UPDATE {} SET {col}=0x{b} WHERE id={} AND HEX({col})='{a}';\n",
                r.source, r.key
            )
        };
        sql.push_str(&update(&old, &new));
        undo.push_str(&update(&new, &old));
    }
    for (name, s) in [
        ("patch", sql),
        ("rollback", undo),
        ("preconditions", pre),
        ("postconditions", post),
    ] {
        fs::write(out.join(format!("{name}.sql")), s)?;
    }
    for file in ["Cn_Res.ini", "StrRes.ini"] {
        let bytes = fs::read(base.join(file))?;
        let mut data = Vec::new();
        let mut count = 0;
        for line in bytes.split_inclusive(|b| *b == b'\n') {
            let value = line.strip_suffix(b"\n").unwrap_or(line);
            let value = value.strip_suffix(b"\r").unwrap_or(value);
            if let Some(r) = changes
                .iter()
                .find(|r| r.source == file && value == format!("{}={}", r.key, r.old).as_bytes())
            {
                data.extend_from_slice(format!("{}={}", r.key, r.new).as_bytes());
                data.extend_from_slice(&line[value.len()..]);
                count += 1;
            } else {
                data.extend_from_slice(line);
            }
        }
        if count != changes.iter().filter(|r| r.source == file).count() {
            return Err("Resource match changed".into());
        }
        fs::write(out.join(file), data)?;
    }
    fs::write(
        out.join("changes.json"),
        serde_json::to_vec_pretty(&changes)?,
    )?;
    fs::write(
        out.join("manifest.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"baselineSql":baseline,"comparison":comparison,"count":changes.len()}),
        )?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matching_identity_cannot_override_a_changed_link_cost_or_format() {
        let sql=b"INSERT INTO `cq_action` (id,id_next,id_nextfail,type,data,param) VALUES (1,2,0,102,0,'Pay~10~%s 9'),(1,2,0,102,0,'Spend 10 %s 9'),(1,2,0,102,0,'Spend~10~%s 8'),(1,2,0,102,0,'Pay~11~%s 9'),(1,2,0,102,0,'Pay~10~%d 9'),(1,3,0,102,0,'Pay~10~%s 9');";
        let rows = catalog(sql, "cq_action").unwrap();
        assert_eq!(action_match(&rows[0], &rows[1]).unwrap(), "Spend~10~%s 9");
        for r in &rows[2..] {
            assert!(action_match(&rows[0], r).is_none());
        }
    }
    #[test]
    fn duplicate_keys_and_sentinels_are_excluded() {
        let data = resources(b"STR_NAME=A\r\nSTR_NAME=B\nNOMATE_NAME=None\n102=Good\n");
        assert_eq!(data, BTreeMap::from([("102".into(), "Good".into())]));
    }
}
