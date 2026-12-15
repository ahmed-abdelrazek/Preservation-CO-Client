//! Match 5065 monster identities using spawn geography and independent 5721 data.
use crate::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fmt::Write,
    fs,
    path::Path,
};

type Record = BTreeMap<String, String>;
pub fn import(args: &[OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err("import-monster-reference <repo> <external-5721-code-root>".into());
    }
    let repo = Path::new(&args[0]).canonicalize()?;
    let source = Path::new(&args[1]).canonicalize()?;
    let destination = repo.join("references/felixco/monster-reference-5721");
    let files = [
        "ServerData/database/Monsters.txt",
        "ServerData/database/Stats.ini",
        "Database/PostgreSql/defaults.sql",
        "Database/PostgreSql/schema.sql",
        "Database/PostgreSql/baseline.json",
        "Database/PostgreSql/README.md",
        "src/Server/FelixCo.Server/Database/MonsterDefinition.cs",
        "src/Server/FelixCo.Server/Database/MonsterCombatStats.cs",
        "src/Server/FelixCo.Server/Database/MonsterClientProfile.cs",
        "src/Server/FelixCo.Server/Database/MonsterClientCatalog.cs",
        "src/Server/FelixCo.Server/Database/ReviewedMonsterStats.cs",
    ];
    let mut manifest = Vec::new();
    for relative in files {
        let from = source.join(relative);
        let to = destination.join(relative);
        if fs::symlink_metadata(&from)?.file_type().is_symlink()
            || fs::metadata(&from)?.len() > 32 * 1024 * 1024
        {
            return Err("Unexpected reference file type/size".into());
        }
        let bytes = fs::read(&from)?;
        if to.exists() {
            if fs::read(&to)? != bytes {
                return Err(format!("Existing monster reference differs: {relative}").into());
            }
        } else {
            fs::create_dir_all(to.parent().ok_or("Missing reference parent")?)?;
            fs::write(&to, &bytes)?;
        }
        manifest
            .push(serde_json::json!({"path":relative,"bytes":bytes.len(),"sha256":sha(&bytes)}));
    }
    if !destination.join("IMPORT.json").exists() {
        fs::write(
            destination.join("IMPORT.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"source":source,"files":manifest,"purpose":"Owner-authorized 5721 monster-name and spawn-region reference"}),
            )?,
        )?;
    }
    println!(
        "Imported/verified {} repository-local monster reference files",
        manifest.len()
    );
    Ok(())
}
fn literals(text: &str, quote: u8) -> Result<Vec<String>> {
    let b = text.as_bytes();
    let mut result = Vec::new();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b',') {
            i += 1;
        }
        if i == b.len() {
            break;
        }
        if b[i] != quote {
            return Err("Expected quoted SQL catalog field".into());
        }
        i += 1;
        let mut value = Vec::new();
        let mut closed = false;
        while i < b.len() {
            if b[i] == quote {
                i += 1;
                if i < b.len() && b[i] == quote {
                    value.push(quote);
                    i += 1;
                    continue;
                }
                closed = true;
                break;
            }
            value.push(b[i]);
            i += 1;
        }
        if !closed {
            return Err("Unterminated SQL catalog field".into());
        }
        result.push(String::from_utf8(value)?);
    }
    Ok(result)
}
fn inserts(sql: &str, table: &str) -> Result<Vec<Record>> {
    let prefix = format!("INSERT INTO {table} (");
    let mut result = Vec::new();
    for line in sql.lines().filter(|line| line.starts_with(&prefix)) {
        let body = &line[prefix.len()..];
        let (columns, values) = body
            .split_once(") VALUES (")
            .ok_or("Unsupported SQL catalog row")?;
        let values = values
            .strip_suffix(");")
            .ok_or("Unterminated SQL catalog row")?;
        let columns = literals(columns, b'"')?;
        let values = literals(values, b'\'')?;
        if columns.len() != values.len() {
            return Err("SQL catalog column/value mismatch".into());
        }
        result.push(columns.into_iter().zip(values).collect());
    }
    if result.is_empty() {
        return Err(format!("Missing {table} catalog").into());
    }
    Ok(result)
}
fn number(r: &Record, key: &str) -> Result<u32> {
    Ok(r.get(key).ok_or("Missing catalog field")?.parse()?)
}
fn unhex(s: &str) -> Result<Vec<u8>> {
    if !s.len().is_multiple_of(2) || s.len() > 65536 {
        return Err("Invalid hex field".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| Ok(u8::from_str_radix(&s[i..i + 2], 16)?))
        .collect()
}
fn tsv(path: &Path, width: usize) -> Result<Vec<Vec<String>>> {
    if fs::metadata(path)?.len() > 32 * 1024 * 1024 {
        return Err("Oversized monster export".into());
    }
    fs::read_to_string(path)?
        .lines()
        .map(|line| {
            let r = line.split('\t').map(str::to_owned).collect::<Vec<_>>();
            if r.len() != width {
                return Err("Unexpected monster export columns".into());
            }
            Ok(r)
        })
        .collect()
}
#[derive(Clone, Serialize)]
struct Monster {
    id: u32,
    name: String,
    look: u32,
    level: u32,
    life: u32,
}
#[derive(Clone, Debug, Serialize)]
struct Spawn {
    map: u32,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    kind: u32,
}
impl Spawn {
    fn exact(&self, other: &Self) -> bool {
        self.map == other.map
            && (self.x, self.y, self.w, self.h) == (other.x, other.y, other.w, other.h)
    }
    fn overlaps(&self, other: &Self) -> bool {
        self.map == other.map
            && self.x <= other.x.saturating_add(other.w)
            && other.x <= self.x.saturating_add(self.w)
            && self.y <= other.y.saturating_add(other.h)
            && other.y <= self.y.saturating_add(self.h)
    }
}
#[derive(Serialize, Deserialize)]
pub struct Match {
    pub id: u32,
    pub original_name: String,
    pub name: Option<String>,
    pub score: u32,
    pub evidence: String,
    pub reference_ids: Vec<u32>,
    pub maps: Vec<u32>,
    pub exact_regions: usize,
    pub overlapping_regions: usize,
    pub lookface: u32,
    pub level: u32,
    pub life: u32,
}
pub fn review(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("review-monsters <repo> <original-export> <new-output>".into());
    }
    let repo = Path::new(&args[0]);
    let source = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    if output.exists() {
        return Err("Use a new monster review output directory".into());
    }
    let path =
        repo.join("references/felixco/monster-reference-5721/Database/PostgreSql/defaults.sql");
    if fs::metadata(&path)?.len() > 32 * 1024 * 1024 {
        return Err("Oversized 5721 catalog".into());
    }
    let sql = fs::read_to_string(path)?;
    let reference = inserts(&sql, "monster_definitions")?
        .into_iter()
        .map(|r| {
            Ok(Monster {
                id: number(&r, "id")?,
                name: r["name"].clone(),
                look: number(&r, "lookface")?,
                level: number(&r, "level")?,
                life: number(&r, "life")?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let reference_spawns = inserts(&sql, "monster_spawns")?
        .into_iter()
        .map(|r| {
            Ok(Spawn {
                map: number(&r, "mapid")?,
                x: number(&r, "bound_x")?,
                y: number(&r, "bound_y")?,
                w: number(&r, "bound_cx")?,
                h: number(&r, "bound_cy")?,
                kind: number(&r, "npctype")?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let native_spawns = tsv(&source.join("generators.tsv"), 8)?
        .into_iter()
        .map(|r| {
            Ok(Spawn {
                map: r[1].parse()?,
                x: r[2].parse()?,
                y: r[3].parse()?,
                w: r[4].parse()?,
                h: r[5].parse()?,
                kind: r[6].parse()?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let mut report = Vec::new();
    let mut markdown = String::from(
        "# Monster identity review\n\n5721 references are supporting evidence for 5065 names. IDs, meshes, levels and stats alone do not establish spawn identity. Automatically accepted rows require a unique English name and overlapping or identical spawn geography. Unresolved rows are retained for review.\n\n| Native ID | Original name | Candidate | Score | Maps | Exact / overlapping regions | Evidence |\n| --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for row in tsv(&source.join("monster-details.tsv"), 8)? {
        let id: u32 = row[0].parse()?;
        let bytes = unhex(&row[1])?;
        let (name, _, errors) = encoding_rs::GBK.decode(&bytes);
        if errors {
            return Err("Invalid original monster GBK".into());
        }
        let look: u32 = row[2].parse()?;
        let level: u32 = row[3].parse()?;
        let life: u32 = row[4].parse()?;
        let spawns = native_spawns
            .iter()
            .filter(|s| s.kind == id)
            .collect::<Vec<_>>();
        let maps = spawns
            .iter()
            .map(|s| s.map)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mut candidates = Vec::new();
        for r in reference
            .iter()
            .filter(|r| r.id == id || r.level == level && r.look == look && r.life == life)
        {
            let other = reference_spawns
                .iter()
                .filter(|s| s.kind == r.id)
                .collect::<Vec<_>>();
            let exact = spawns
                .iter()
                .filter(|s| other.iter().any(|o| s.exact(o)))
                .count();
            let overlaps = spawns
                .iter()
                .filter(|s| other.iter().any(|o| s.overlaps(o)))
                .count();
            let score = if exact > 0 {
                100
            } else if overlaps > 0 {
                40
            } else {
                0
            } + u32::from(r.id == id) * 20
                + u32::from(r.look == look) * 15
                + u32::from(r.life == life) * 15;
            candidates.push((score, r, exact, overlaps));
        }
        candidates.sort_by_key(|c| std::cmp::Reverse(c.0));
        let top = candidates.first().map(|c| c.0).unwrap_or(0);
        let best = candidates
            .iter()
            .take_while(|c| c.0 == top)
            .collect::<Vec<_>>();
        let labels = best
            .iter()
            .map(|c| c.1.name.clone())
            .collect::<BTreeSet<_>>();
        let exact = best.iter().map(|c| c.2).max().unwrap_or(0);
        let overlaps = best.iter().map(|c| c.3).max().unwrap_or(0);
        let candidate = labels
            .iter()
            .next()
            .filter(|s| {
                labels.len() == 1
                    && s.is_ascii()
                    && s.len() <= 15
                    && !s.contains(char::is_whitespace)
                    && top >= 65
                    && overlaps > 0
                    && best.iter().any(|c| {
                        c.1.level == level
                            || c.2 > 0 && c.1.id == id && c.1.look == look && c.1.life == life
                    })
            })
            .cloned();
        let evidence = if candidate.is_some() {
            if exact > 0 {
                "Unique name; same map and exact spawn rectangle"
            } else {
                "Unique name; same map and overlapping spawn region"
            }
        } else if labels.len() > 1 {
            "Ambiguous reference names"
        } else if spawns.is_empty() {
            "No static spawn; dynamic/quest evidence needed"
        } else {
            "No sufficiently supported spawn match"
        }
        .to_string();
        let record = Match {
            id,
            original_name: name.into_owned(),
            name: candidate,
            score: top,
            evidence,
            reference_ids: best.iter().map(|c| c.1.id).collect(),
            maps,
            exact_regions: exact,
            overlapping_regions: overlaps,
            lookface: look,
            level,
            life,
        };
        writeln!(
            markdown,
            "| {} | {} | {} | {} | {:?} | {} / {} | {} |",
            id,
            record.original_name,
            record.name.as_deref().unwrap_or("UNRESOLVED"),
            top,
            record.maps,
            exact,
            overlaps,
            record.evidence
        )?;
        report.push(record);
    }
    fs::create_dir_all(output)?;
    fs::write(
        output.join("review.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    fs::write(output.join("review.md"), markdown)?;
    fs::write(
        output.join("sources.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"schema":1,"referenceDefaultsSha256":sha(sql.as_bytes()),"nativeMonstersSha256":sha(&fs::read(source.join("monster-details.tsv"))?),"nativeGeneratorsSha256":sha(&fs::read(source.join("generators.tsv"))?)}),
        )?,
    )?;
    fs::write(
        output.join("native-spawns.json"),
        serde_json::to_vec_pretty(&native_spawns)?,
    )?;
    fs::write(
        output.join("reference-spawns.json"),
        serde_json::to_vec_pretty(&reference_spawns)?,
    )?;
    fs::write(
        output.join("reference-monsters.json"),
        serde_json::to_vec_pretty(&reference)?,
    )?;
    println!(
        "Reviewed {} native monster types; {} supported by reference geography",
        report.len(),
        report.iter().filter(|r| r.name.is_some()).count()
    );
    Ok(())
}

pub use patch::patch;
use patch::sha;
mod patch;
#[cfg(test)]
#[path = "tests/monster_review.rs"]
mod tests;
