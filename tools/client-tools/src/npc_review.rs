//! Conservative Market placement review. Preserve native NPC identities/behavior.
use crate::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, ffi::OsString, fs, path::Path};

use crate::enums::npc_review::Value;
pub(crate) type Row = BTreeMap<String, Value>;
pub(crate) fn text(v: &Value) -> String {
    match v {
        Value::Null => "NULL".into(),
        Value::Bytes(b) => String::from_utf8_lossy(b).into_owned(),
    }
}
pub(crate) fn n(row: &Row, key: &str) -> Result<u32> {
    let value = text(row.get(key).ok_or("Missing NPC field")?);
    value
        .parse()
        .map_err(|_| format!("Invalid NPC numeric field {key}: {value}").into())
}
fn read(path: &Path) -> Result<Vec<u8>> {
    if fs::metadata(path)?.len() > 64 * 1024 * 1024 {
        return Err("Oversized NPC reference".into());
    }
    Ok(fs::read(path)?)
}
fn sha(b: &[u8]) -> String {
    sandbox_net::crypto::digest_hex(Sha256::digest(b))
}
fn space(b: &[u8], i: &mut usize) {
    while *i < b.len() && b[*i].is_ascii_whitespace() {
        *i += 1;
    }
}
fn atom(b: &[u8], i: &mut usize) -> Result<Value> {
    space(b, i);
    let mut value = Vec::new();
    if b.get(*i) == Some(&b'\'') {
        *i += 1;
        let mut closed = false;
        while *i < b.len() {
            let c = b[*i];
            *i += 1;
            if c == b'\'' {
                if b.get(*i) == Some(&b'\'') {
                    value.push(c);
                    *i += 1;
                } else {
                    closed = true;
                    break;
                }
            } else if c == b'\\' {
                let c = *b.get(*i).ok_or("Truncated SQL escape")?;
                *i += 1;
                value.push(match c {
                    b'0' => 0,
                    b'n' => b'\n',
                    b'r' => b'\r',
                    b't' => b'\t',
                    b'b' => 8,
                    b'Z' => 26,
                    _ => c,
                });
            } else {
                value.push(c);
            }
        }
        if !closed {
            return Err("Unterminated SQL value".into());
        }
        return Ok(Value::Bytes(value));
    }
    let start = *i;
    while *i < b.len() && !b",)".contains(&b[*i]) {
        *i += 1;
    }
    let token = b[start..*i].trim_ascii();
    if token.is_empty() {
        return Err("Empty SQL value".into());
    }
    if token.eq_ignore_ascii_case(b"NULL") {
        return Ok(Value::Null);
    }
    if token.starts_with(b"0x") {
        let s = std::str::from_utf8(&token[2..])?;
        if s.len() % 2 != 0 {
            return Err("Odd SQL hex literal".into());
        }
        for i in (0..s.len()).step_by(2) {
            value.push(u8::from_str_radix(&s[i..i + 2], 16)?);
        }
        return Ok(Value::Bytes(value));
    }
    if !token
        .iter()
        .all(|c| c.is_ascii_digit() || b"-+.".contains(c))
    {
        return Err("Unsupported SQL expression in catalog".into());
    }
    let canonical = std::str::from_utf8(token)?.parse::<i128>()?.to_string();
    Ok(Value::Bytes(canonical.into_bytes()))
}
fn tuples(b: &[u8]) -> Result<Vec<Vec<Value>>> {
    let mut i = 0;
    let mut rows = Vec::new();
    loop {
        space(b, &mut i);
        if b.get(i) != Some(&b'(') {
            return Err("Expected SQL tuple".into());
        }
        i += 1;
        let mut row = Vec::new();
        loop {
            row.push(atom(b, &mut i)?);
            space(b, &mut i);
            match b.get(i) {
                Some(b',') => i += 1,
                Some(b')') => {
                    i += 1;
                    break;
                }
                _ => return Err("Invalid SQL tuple separator".into()),
            }
        }
        rows.push(row);
        if rows.len() > 100000 {
            return Err("Oversized SQL catalog".into());
        }
        space(b, &mut i);
        match b.get(i) {
            Some(b',') => i += 1,
            Some(b';') => {
                i += 1;
                space(b, &mut i);
                if i != b.len() {
                    return Err("Trailing SQL catalog text".into());
                }
                break;
            }
            None => break,
            _ => return Err("Invalid SQL tuple suffix".into()),
        }
    }
    Ok(rows)
}
fn unquote(s: &str) -> String {
    s.trim().trim_matches(['`', '"']).to_ascii_lowercase()
}
pub(crate) fn catalog(bytes: &[u8], table: &str) -> Result<Vec<Row>> {
    let mut schema = Vec::new();
    let mut in_schema = false;
    let mut result = Vec::new();
    for line in bytes.split(|b| *b == b'\n') {
        let line = line.trim_ascii();
        let header = String::from_utf8_lossy(line);
        if header.starts_with(&format!("CREATE TABLE `{table}`"))
            || header.starts_with(&format!("CREATE TABLE IF NOT EXISTS `{table}`"))
        {
            in_schema = true;
            continue;
        }
        if in_schema {
            if line.starts_with(b")") {
                in_schema = false;
            } else if line.starts_with(b"`") {
                schema.push(
                    header
                        .split('`')
                        .nth(1)
                        .ok_or("Invalid schema column")?
                        .to_ascii_lowercase(),
                );
            }
            continue;
        }
        let prefixes = [
            format!("INSERT INTO `{table}` "),
            format!("INSERT INTO \"{table}\" "),
            format!("INSERT INTO {table} "),
        ];
        if !prefixes.iter().any(|p| line.starts_with(p.as_bytes())) {
            continue;
        }
        let at = line
            .windows(6)
            .position(|w| w == b"VALUES")
            .ok_or("Missing SQL VALUES")?;
        let before = std::str::from_utf8(&line[..at])?;
        let columns = if let Some(start) = before.find('(') {
            let end = before.rfind(')').ok_or("Missing SQL column list")?;
            before[start + 1..end]
                .split(',')
                .map(unquote)
                .collect::<Vec<_>>()
        } else {
            schema.clone()
        };
        if columns.is_empty() {
            return Err("Missing NPC table schema".into());
        }
        for values in tuples(&line[at + 6..])? {
            if values.len() != columns.len() {
                return Err("NPC column/value mismatch".into());
            }
            let row = columns.iter().cloned().zip(values).collect::<Row>();
            if row.len() != columns.len() {
                return Err("Duplicate NPC column".into());
            }
            result.push(row);
        }
    }
    if result.is_empty() {
        return Err(format!("Missing {table} NPC records").into());
    }
    Ok(result)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Npc {
    pub id: u32,
    pub name: String,
    pub look: u32,
    pub map: u32,
    pub x: u32,
    pub y: u32,
    pub kind: u32,
}
fn native(row: &Row) -> Result<Npc> {
    if row.get("mapid") == Some(&Value::Null) {
        return Ok(Npc {
            id: n(row, "id")?,
            name: text(&row["name"]),
            look: 0,
            map: 0,
            x: 0,
            y: 0,
            kind: 0,
        });
    }
    Ok(Npc {
        id: n(row, "id")?,
        name: text(&row["name"]),
        look: n(row, "lookface")?,
        map: n(row, "mapid")?,
        x: n(row, "cellx")?,
        y: n(row, "celly")?,
        kind: n(row, "type")?,
    })
}
fn npcs(bytes: &[u8], table: &str, fields: [&str; 7]) -> Result<Vec<Npc>> {
    catalog(bytes, table)?
        .iter()
        .map(|r| {
            Ok(Npc {
                id: n(r, fields[0])?,
                name: r.get(fields[1]).map(text).unwrap_or_default(),
                look: n(r, fields[2])?,
                map: n(r, fields[3])?,
                x: n(r, fields[4])?,
                y: n(r, fields[5])?,
                kind: n(r, fields[6])?,
            })
        })
        .collect()
}
fn paths<'a>(args: &'a [OsString], usage: &str) -> Result<(&'a Path, &'a Path, &'a Path)> {
    if args.len() != 3 {
        return Err(usage.to_owned().into());
    }
    Ok((
        Path::new(&args[0]),
        Path::new(&args[1]),
        Path::new(&args[2]),
    ))
}
pub fn review(args: &[OsString]) -> Result<()> {
    let (root, source, output) = paths(
        args,
        "review-market <repo> <snapshot-directory> <new-private-review>",
    )?;
    if output.exists() {
        return Err("Use a new Market review directory".into());
    }
    let current = read(&source.join("cq.sql"))?;
    let redux_path = root.join("references/conquer/emulators/Redux 3.05/Nov_16_Backup.sql");
    let redux_sql = read(&redux_path)?;
    let older_path = root.join("references/conquer/emulators/ConquerServer/conquerserver.sql");
    let older_sql = read(&older_path)?;
    let later_path =
        root.join("references/felixco/monster-reference-5721/Database/PostgreSql/defaults.sql");
    let later_sql = read(&later_path)?;
    let live = catalog(&current, "cq_npc")?
        .iter()
        .map(native)
        .collect::<Result<Vec<_>>>()?;
    let redux = npcs(
        &redux_sql,
        "npcs",
        ["uid", "name", "mesh", "map", "x", "y", "type"],
    )?;
    let older = npcs(
        &older_sql,
        "npc",
        ["uid", "name", "type", "mapid", "x", "y", "facing"],
    )?;
    let later = catalog(&later_sql, "npcs")?
        .iter()
        .map(native)
        .collect::<Result<Vec<_>>>()?;
    let mut rows = Vec::new();
    for npc in live.iter().filter(|n| n.map == 1036) {
        let refs = |data: &[Npc]| {
            data.iter()
                .filter(|n| n.id == npc.id)
                .cloned()
                .collect::<Vec<_>>()
        };
        let models = |data: &[Npc]| {
            data.iter()
                .filter(|n| n.map == 1036 && n.look / 10 == npc.look / 10)
                .cloned()
                .collect::<Vec<_>>()
        };
        rows.push(serde_json::json!({"native":npc,"redux":refs(&redux),"older":refs(&older),"later5721":refs(&later),"reduxByModel":models(&redux),"olderByModel":models(&older),"laterByModel":models(&later)}));
    }
    fs::create_dir(output)?;
    fs::write(
        output.join("review.json"),
        serde_json::to_vec_pretty(&rows)?,
    )?;
    fs::write(
        output.join("sources.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"snapshot":sha(&current),"redux":sha(&redux_sql),"older":sha(&older_sql),"later5721":sha(&later_sql)}),
        )?,
    )?;
    let mut report = String::from(
        "# Market NPC placement comparison\n\nOnly native Market records are listed. References do not authorize new NPCs or quest changes.\n\n| ID | Native name | Native position / mesh | Redux position / mesh | Older source | 5721 position / mesh |\n| --- | --- | --- | --- | --- | --- |\n",
    );
    for row in &rows {
        let npc: Npc = serde_json::from_value(row["native"].clone())?;
        let label = |field: &str| -> Result<String> {
            let list: Vec<Npc> = serde_json::from_value(row[field].clone())?;
            Ok(list
                .iter()
                .map(|n| format!("{}:({},{}) / {}", n.map, n.x, n.y, n.look))
                .collect::<Vec<_>>()
                .join("; "))
        };
        report += &format!(
            "| {} | {} | ({},{}) / {} | {} | {} | {} |\n",
            npc.id,
            npc.name,
            npc.x,
            npc.y,
            npc.look,
            label("redux")?,
            label("older")?,
            label("later5721")?
        );
    }
    fs::write(output.join("review.md"), report)?;
    println!("Reviewed {} Market NPCs; no changes applied", rows.len());
    Ok(())
}
#[derive(Serialize, Deserialize)]
struct Change {
    before: Npc,
    after: Npc,
    evidence: String,
}
#[derive(Serialize, Deserialize)]
struct Plan {
    schema: u32,
    sources: serde_json::Value,
    entries: Vec<Change>,
    unresolved: Vec<u32>,
}
fn position(npc: &Npc) -> (u32, u32, u32) {
    (npc.map, npc.x, npc.y)
}
fn matching(value: &serde_json::Value, key: &str, npc: &Npc) -> Result<Vec<Npc>> {
    let rows: Vec<Npc> = serde_json::from_value(value[key].clone())?;
    Ok(rows
        .into_iter()
        .filter(|n| n.id == npc.id && n.look / 10 == npc.look / 10 && n.map > 0)
        .collect())
}
fn choose(row: &serde_json::Value, before: &Npc) -> Result<Option<(Npc, String)>> {
    let primary = matching(row, "redux", before)?;
    let older = matching(row, "older", before)?;
    let later = matching(row, "later5721", before)?;
    if primary.len() == 1 {
        return Ok(Some((
            primary[0].clone(),
            "Redux ID and model; takes precedence over later relocations and 5017 differences"
                .into(),
        )));
    }
    if primary.is_empty()
        && older.len() == 1
        && later.len() == 1
        && position(&older[0]) == position(&later[0])
    {
        return Ok(Some((older[0].clone(),"5017 and 5721 agree on ID, model and location; no matching Redux identity; inferred stable 5065 placement".into())));
    }
    Ok(None)
}
pub fn plan(args: &[OsString]) -> Result<()> {
    let (_root, review, output) = paths(
        args,
        "plan-market <repo> <review-directory> <new-plan.json>",
    )?;
    if output.exists() {
        return Err("Preserve the reviewed Market plan".into());
    }
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&read(&review.join("review.json"))?)?;
    let mut entries = Vec::new();
    let mut unresolved = Vec::new();
    for row in &rows {
        let before: Npc = serde_json::from_value(row["native"].clone())?;
        let selected = choose(row, &before)?;
        if let Some((target, evidence)) = selected {
            let mut after = before.clone();
            after.map = target.map;
            after.x = target.x;
            after.y = target.y;
            entries.push(Change {
                before,
                after,
                evidence,
            });
        } else {
            unresolved.push(before.id);
        }
    }
    let sources = serde_json::from_slice(&read(&review.join("sources.json"))?)?;
    let plan = Plan {
        schema: 1,
        sources,
        entries,
        unresolved,
    };
    fs::write(output, serde_json::to_vec_pretty(&plan)?)?;
    println!(
        "Market plan: {} supported identities; {} unresolved; inspect before patch generation",
        plan.entries.len(),
        plan.unresolved.len()
    );
    Ok(())
}
fn load_plan(root: &Path) -> Result<(Plan, Vec<u8>)> {
    let bytes = read(&root.join("tools/server-lab/market-npcs.json"))?;
    let plan: Plan = serde_json::from_slice(&bytes)?;
    if plan.schema != 1 {
        return Err("Unexpected Market plan schema".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for entry in &plan.entries {
        if !ids.insert(entry.before.id)
            || entry.before.id != entry.after.id
            || entry.before.look != entry.after.look
            || entry.before.name != entry.after.name
            || entry.before.kind != entry.after.kind
            || entry.before.map != 1036
        {
            return Err("Market dictionary changes identity/behavior or repeats an NPC".into());
        }
    }
    for (key, path) in [
        (
            "redux",
            "references/conquer/emulators/Redux 3.05/Nov_16_Backup.sql",
        ),
        (
            "older",
            "references/conquer/emulators/ConquerServer/conquerserver.sql",
        ),
        (
            "later5721",
            "references/felixco/monster-reference-5721/Database/PostgreSql/defaults.sql",
        ),
    ] {
        if plan.sources[key] != sha(&read(&root.join(path))?) {
            return Err("Market reference digest changed; repeat review".into());
        }
    }
    Ok((plan, bytes))
}

pub(crate) use migration::*;
pub fn offline_town(args: &[OsString]) -> Result<()> {
    use sandbox_data::offline_town::{Post, Resident, Town};
    let [input, directory] = args else {
        return Err("Expected baseline SQL and UI cache directory".into());
    };
    let sql = read(Path::new(input))?;
    let mut town = Town {
        map: 1002,
        npcs: Vec::new(),
        guards: Vec::new(),
    };
    for table in ["cq_npc", "cq_dynanpc"] {
        for row in catalog(&sql, table)? {
            if row.get("mapid") == Some(&Value::Null) || n(&row, "mapid")? != town.map {
                continue;
            }
            town.npcs.push(Resident {
                id: n(&row, "id")?,
                name: text(row.get("name").ok_or("Missing NPC name")?),
                position: [n(&row, "cellx")?.try_into()?, n(&row, "celly")?.try_into()?],
                look: n(&row, "lookface")?.try_into()?,
                kind: n(&row, "type")?.try_into()?,
                sort: n(&row, "sort")?.try_into()?,
            });
        }
    }
    let mut types = BTreeMap::new();
    for row in catalog(&sql, "cq_monstertype")? {
        types.insert(n(&row, "id")?, row);
    }
    for row in catalog(&sql, "cq_generator")? {
        let kind = n(&row, "npctype")?;
        if n(&row, "mapid")? != town.map || !matches!(kind, 900 | 910 | 911) {
            continue;
        }
        let guard = types.get(&kind).ok_or("Missing guard type")?;
        town.guards.push(Post {
            id: n(&row, "id")?,
            origin: [
                n(&row, "bound_x")?.try_into()?,
                n(&row, "bound_y")?.try_into()?,
            ],
            size: [
                n(&row, "bound_cx")?.try_into()?,
                n(&row, "bound_cy")?.try_into()?,
            ],
            count: n(&row, "maxnpc")?.try_into()?,
            look: n(guard, "lookface")?,
            name: text(guard.get("name").ok_or("Missing guard name")?),
            level: n(guard, "level")?.try_into()?,
            health: n(guard, "life")?.try_into()?,
        });
    }
    if town.npcs.is_empty() || town.guards.is_empty() {
        return Err("Incomplete Twin City baseline".into());
    }
    let out = Path::new(directory).join("offline-town.json");
    fs::write(out, serde_json::to_vec(&town)?)?;
    println!(
        "Twin City: {} NPCs, {} generators, {} guards",
        town.npcs.len(),
        town.guards.len(),
        town.guards
            .iter()
            .map(|g| usize::from(g.count))
            .sum::<usize>()
    );
    Ok(())
}
mod migration;
pub(crate) mod services;
pub(crate) use relocations::*;
mod relocations;
#[cfg(test)]
#[path = "tests/npc_review.rs"]
mod tests;
