//! Private server localization: strict GBK decoding, protected parameters and guarded SQL.
use crate::Result;
use encoding_rs::GBK;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs,
    path::Path,
};

#[derive(Serialize, Deserialize, Debug)]
struct Row {
    table: String,
    id: u32,
    hex: String,
    text: String,
    fields: Vec<i64>,
}
#[derive(Serialize, Deserialize)]
struct Resource {
    name: String,
    sha256: String,
    text: String,
}
#[derive(Serialize, Deserialize)]
struct Plan {
    schema: u32,
    rows: Vec<Row>,
    resources: Vec<Resource>,
}
#[derive(Serialize, Deserialize)]
struct Change {
    table: String,
    id: u32,
    before: String,
    after: String,
}

fn is_cjk(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}')
}
fn unhex(s: &str) -> Result<Vec<u8>> {
    if !s.len().is_multiple_of(2) || s.len() > 65536 {
        return Err("Invalid hex text length".into());
    }
    s.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|v| Ok(u8::from_str_radix(std::str::from_utf8(v)?, 16)?))
        .collect()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}
fn decode(bytes: &[u8]) -> Result<String> {
    GBK.decode_without_bom_handling_and_without_replacement(bytes)
        .map(|s| s.into_owned())
        .ok_or_else(|| "Invalid GBK input; refusing lossy conversion".into())
}
fn read_rows(source: &Path) -> Result<Vec<Row>> {
    let mut rows = Vec::new();
    for (file, table) in [
        ("npcs.tsv", "cq_npc"),
        ("monsters.tsv", "cq_monstertype"),
        ("dynamic-npcs.tsv", "cq_dynanpc"),
        ("actions.tsv", "cq_action"),
    ] {
        let mut seen = BTreeSet::new();
        for line in fs::read_to_string(source.join(file))?.lines() {
            let parts: Vec<_> = line.split('\t').collect();
            let action = table == "cq_action";
            if parts.len()
                != if action {
                    6
                } else if table == "cq_npc" {
                    4
                } else {
                    3
                }
            {
                return Err(format!("Unexpected {file} export columns").into());
            }
            let id = parts[0].parse()?;
            if !seen.insert(id) {
                return Err("Duplicate exported ID".into());
            }
            let raw = parts[if action { 5 } else { 1 }].to_owned();
            let fields = if action { &parts[1..5] } else { &parts[2..] };
            rows.push(Row {
                table: table.into(),
                id,
                text: decode(&unhex(&raw)?)?,
                hex: raw,
                fields: fields
                    .iter()
                    .map(|v| v.parse())
                    .collect::<std::result::Result<_, _>>()?,
            });
        }
    }
    Ok(rows)
}

/// Leave percent substitutions, printf conversions, numbers and escapes out of MT.
fn pieces(text: &str) -> Vec<(String, bool)> {
    let chars: Vec<char> = text.chars().collect();
    let mut output = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        let begin = i;
        if chars[i] == '%' {
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || "_.$+-#".contains(chars[i]))
            {
                i += 1;
            }
            if i < chars.len() && chars[i] == '%' {
                i += 1;
            }
        } else if chars[i].is_ascii_digit() {
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_digit() || ".,:/-".contains(chars[i])) {
                i += 1;
            }
        } else if chars[i] == '\\' && i + 1 < chars.len() {
            i += 2;
        } else {
            i += 1;
            continue;
        }
        if start < begin {
            output.push((chars[start..begin].iter().collect(), false));
        }
        output.push((chars[begin..i].iter().collect(), true));
        start = i;
    }
    if start < chars.len() {
        output.push((chars[start..].iter().collect(), false));
    }
    output
}
fn visible_action(kind: i64) -> bool {
    matches!(
        kind,
        101 | 102 | 103 | 120 | 125 | 303 | 315 | 498 | 1010 | 1022 | 1101
    )
}
fn format_codes(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut result = Vec::new();
    while i < c.len() {
        if c[i] != '%' {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        if i < c.len() && c[i] == '%' {
            i += 1;
            result.push("%%".into());
            continue;
        }
        let mut end = i;
        while end < c.len() && (c[end].is_ascii_alphanumeric() || c[end] == '_') {
            end += 1;
        }
        if c[i..end].contains(&'_') {
            i = end;
        } else {
            while i < c.len() && "-+ #0".contains(c[i]) {
                i += 1;
            }
            while i < c.len() && c[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < c.len() && c[i] == '.' && c[i + 1].is_ascii_digit() {
                i += 1;
                while i < c.len() && c[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if i + 2 < c.len() && c[i..i + 3] == ['I', '6', '4'] {
                i += 3;
            }
            while i < c.len() && "hlLw".contains(c[i]) {
                i += 1;
            }
            if i < c.len() && "cCdiouxXeEfgGaAnpsSZ".contains(c[i]) {
                i += 1;
            } else {
                i = start + 1;
            }
        }
        result.push(c[start..i].iter().collect());
    }
    result
}
fn body(row: &Row) -> Result<(String, String, String)> {
    let kind = row.fields[2];
    if matches!(kind, 102 | 120 | 498) {
        let (text, link) = row
            .text
            .rsplit_once(' ')
            .ok_or("Missing dialog choice link")?;
        link.parse::<u32>()?;
        Ok((String::new(), text.into(), format!(" {link}")))
    } else if kind == 103 {
        let p: Vec<_> = row.text.splitn(3, ' ').collect();
        if p.len() != 3 {
            return Err("Invalid dialog input parameters".into());
        }
        p[0].parse::<u32>()?;
        p[1].parse::<u32>()?;
        Ok((format!("{} {} ", p[0], p[1]), p[2].into(), String::new()))
    } else {
        Ok((String::new(), row.text.clone(), String::new()))
    }
}
fn add_jobs(text: &str, jobs: &mut BTreeSet<String>) {
    for (part, protected) in pieces(&text.replace('~', " ")) {
        if !protected && part.chars().any(is_cjk) {
            jobs.insert(part.trim().into());
        }
    }
}
pub fn inspect(args: &[OsString]) -> Result<()> {
    if args.len() != 2 {
        return Err("usage: inspect-server-text <repo> <hex-export>".into());
    }
    let rows = read_rows(Path::new(&args[1]))?;
    for table in ["cq_npc", "cq_monstertype", "cq_dynanpc", "cq_action"] {
        let selected: Vec<_> = rows
            .iter()
            .filter(|r| r.table == table && r.text.chars().any(is_cjk))
            .collect();
        println!(
            "{table}: {} Chinese rows, {} distinct texts",
            selected.len(),
            selected
                .iter()
                .map(|r| &r.text)
                .collect::<BTreeSet<_>>()
                .len()
        );
    }
    Ok(())
}
pub fn prepare(args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return Err("usage: prepare-server-english <repo> <hex-export> <new-output>".into());
    }
    let root = Path::new(&args[0]);
    if !root.join("AGENTS.md").is_file() {
        return Err("Expected the project repository".into());
    }
    let output = Path::new(&args[2]);
    if output.exists() {
        return Err("English plan output must be new".into());
    }
    let rows = read_rows(Path::new(&args[1]))?;
    let mut jobs = BTreeSet::new();
    for row in &rows {
        if row.table == "cq_action" {
            if visible_action(row.fields[2]) && row.text.chars().any(is_cjk) {
                add_jobs(&body(row)?.1, &mut jobs);
            }
        } else {
            add_jobs(&row.text, &mut jobs);
        }
    }
    let mut resources = Vec::new();
    for name in ["Cn_Res.ini", "StrRes.ini"] {
        let bytes = fs::read(Path::new(&args[1]).join(name))?;
        let text = decode(&bytes)?;
        for line in text.lines() {
            if let Some((_, value)) = line.split_once('=') {
                add_jobs(value, &mut jobs);
            }
        }
        resources.push(Resource {
            name: name.into(),
            sha256: sandbox_net::crypto::digest_hex(Sha256::digest(&bytes)),
            text,
        });
    }
    fs::create_dir_all(output)?;
    fs::write(
        output.join("plan.json"),
        serde_json::to_vec_pretty(&Plan {
            schema: 1,
            rows,
            resources,
        })?,
    )?;
    fs::write(output.join("jobs.json"), serde_json::to_vec_pretty(&jobs)?)?;
    println!(
        "Prepared {} distinct translation segments; protected codes never enter the translation engine.",
        jobs.len()
    );
    Ok(())
}
fn ascii(text: &str) -> Result<String> {
    let text = text
        .replace('％', " percent")
        .chars()
        .map(|c| {
            if ('\u{ff01}'..='\u{ff5e}').contains(&c) {
                char::from_u32(c as u32 - 0xfee0).unwrap()
            } else {
                c
            }
        })
        .collect::<String>();
    let text = text
        .replace(['“', '”'], "\"")
        .replace(['‘', '’'], "'")
        .replace(['—', '–'], "-")
        .replace('…', "...")
        .replace('，', ",")
        .replace('。', ".")
        .replace('！', "!")
        .replace('？', "?")
        .replace('：', ":")
        .replace('；', ";")
        .replace('（', "(")
        .replace('）', ")")
        .replace('、', ",")
        .replace(['▁', '　'], " ")
        .replace('é', "e")
        .replace('ü', "u")
        .replace(['•', '♪'], "*")
        .replace('《', "<")
        .replace('》', ">")
        .replace('【', "[")
        .replace('】', "]")
        .replace('\u{a0}', " ");
    if !text.is_ascii() || text.bytes().any(|c| c < 32 && c != b'\t') {
        return Err(format!("Translation is not printable English: {text}").into());
    }
    Ok(text)
}
fn translate(text: &str, translations: &BTreeMap<String, String>) -> Result<String> {
    let mut output = String::new();
    for (part, protected) in pieces(&text.replace('~', " ")) {
        if protected || !part.chars().any(is_cjk) {
            output.push_str(&ascii(&part)?);
            continue;
        }
        let translated = translations
            .get(part.trim())
            .ok_or_else(|| format!("Missing translation: {}", part.trim()))?;
        let translated = ascii(translated)?;
        if translated.trim().is_empty() {
            return Err("Empty translation".into());
        }
        if !output.is_empty() && !output.ends_with(char::is_whitespace) {
            output.push(' ');
        }
        output.push_str(translated.trim());
        output.push(' ');
    }
    Ok(output.trim().to_owned())
}
fn short_name(text: &str) -> String {
    let words: Vec<String> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let mut c = s.chars();
            format!("{}{}", c.next().unwrap().to_ascii_uppercase(), c.as_str())
        })
        .collect();
    let mut name = words.concat();
    if name.is_empty() {
        name = "Unnamed".into();
    }
    if name.len() > 15 {
        name = words
            .iter()
            .filter(|s| !matches!(s.to_ascii_lowercase().as_str(), "the" | "of" | "a" | "an"))
            .cloned()
            .collect::<String>();
    }
    if name.len() > 15 {
        name = name
            .chars()
            .enumerate()
            .filter(|(i, c)| *i == 0 || !"aeiou".contains(*c))
            .map(|(_, c)| c)
            .collect();
    }
    name.truncate(15);
    name
}
fn chunks(text: &str, limit: usize) -> Result<Vec<String>> {
    if !text.is_ascii() {
        return Err("Non-ASCII text before length validation".into());
    }
    let mut result = Vec::new();
    let mut remaining = text.trim();
    while remaining.len() > limit {
        let cut = remaining[..=limit]
            .rfind(' ')
            .filter(|v| *v > 0)
            .ok_or("Cannot split an overlong protected token")?;
        result.push(remaining[..cut].into());
        remaining = remaining[cut..].trim_start();
    }
    result.push(remaining.into());
    Ok(result)
}

pub use build::{build, events};
mod build;
pub(crate) mod reference;
#[cfg(test)]
#[path = "tests/localization.rs"]
mod tests;
