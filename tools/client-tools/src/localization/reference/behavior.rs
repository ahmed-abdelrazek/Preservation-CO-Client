//! Reviewed mappings across versions with different task and action identities.
use super::*;
use std::collections::BTreeSet;
const LOCAL: &str = "deaa1accf4448534cf63b04cd0b7bc4a2a7e4b1c466fc051551cb6d6fa7cc6d3";
const ENGLISH: &str = "d2ec9666f894f4cc171947f59a31ac302459f0303fc75dd6de036a1aaf142273";
#[derive(Deserialize)]
struct Pair {
    npc: [u32; 2],
    rename: bool,
    anchors: Vec<[u32; 2]>,
    lines: Vec<[u32; 2]>,
}
struct Action {
    kind: u32,
    next: u32,
    fail: u32,
    data: String,
    param: String,
}
struct Graph {
    actions: BTreeMap<u32, Action>,
    tasks: BTreeMap<u32, u32>,
    npcs: BTreeMap<u32, (String, u32)>,
}
impl Graph {
    fn read(path: &Path, expected: &str) -> Result<Self> {
        if sandbox_net::crypto::digest_hex(Sha256::digest(fs::read(path)?)) != expected {
            return Err(format!("Unreviewed SQL {}", path.display()).into());
        }
        let sql = read_tables(path)?;
        let mut tasks = BTreeMap::new();
        for r in catalog(&sql, "cq_task")? {
            tasks.insert(n(&r, "id")?, n(&r, "id_next")?);
        }
        let mut npcs = BTreeMap::new();
        for r in catalog(&sql, "cq_npc")? {
            npcs.insert(n(&r, "id")?, (text(&r["name"]), n(&r, "task0")?));
        }
        let mut actions = BTreeMap::new();
        for r in catalog(&sql, "cq_action")? {
            actions.insert(
                n(&r, "id")?,
                Action {
                    kind: n(&r, "type")?,
                    next: n(&r, "id_next")?,
                    fail: n(&r, "id_nextfail")?,
                    data: text(&r["data"]),
                    param: text(&r["param"]),
                },
            );
        }
        Ok(Self {
            actions,
            tasks,
            npcs,
        })
    }
    fn reachable(&self, id: u32) -> BTreeSet<u32> {
        let mut seen = BTreeSet::new();
        let mut queue = vec![];
        let root = self.npcs[&id].1;
        queue.extend(self.tasks.get(&root).copied());
        while let Some(id) = queue.pop() {
            let Some(a) = self.actions.get(&id) else {
                continue;
            };
            if id == 0 || !seen.insert(id) {
                continue;
            }
            queue.extend([a.next, a.fail]);
            let mut words = a.param.split_ascii_whitespace();
            let task = match a.kind {
                102 | 120 => words.next_back(),
                103 => words.nth(1),
                _ => None,
            };
            if let Some(t) = task.and_then(|v| v.parse::<u32>().ok()).filter(|v| *v != 0) {
                queue.extend(self.tasks.get(&t).copied());
            }
        }
        seen
    }
}
fn equivalent(a: &Action, b: &Action) -> bool {
    if a.kind != b.kind || a.data != b.data {
        return false;
    }
    if a.kind != 1003 {
        return a.param.eq_ignore_ascii_case(&b.param);
    }
    let coords = |s: &str| {
        s.split_ascii_whitespace()
            .map(str::parse::<u32>)
            .collect::<std::result::Result<Vec<_>, _>>()
    };
    let (Ok(x), Ok(y)) = (coords(&a.param), coords(&b.param)) else {
        return false;
    };
    x.len() >= 3
        && y.len() >= 3
        && x[0] == y[0]
        && x[3..] == y[3..]
        && (x[0] == 1036 || (x[1].abs_diff(y[1]) <= 14 && x[2].abs_diff(y[2]) <= 14))
}
// Keep the local destination list, skill requirements and crafting services.
fn wording(id: u32, s: &str) -> String {
    let s = s
        .strip_prefix("Hello %user_name. ")
        .or_else(|| s.strip_prefix("Hello %user_name, "))
        .unwrap_or(s);
    match id {
        11361 | 11411 => "Which city do you wish to go to? It costs 100 silver.",
        11362 => "Phoenix~Castle.",
        11363 => "Desert~City.",
        11364 => "Ape~City.",
        11369 => "Bird~Island.",
        11365 => "Mining~Cave.",
        11412 | 11415 | 11442 | 11462 => "Twin~City.",
        5059000 => {
            "Here you can compose or enchant equipment and craft items. What do you want to do?"
        }
        9518720 => "Compose~+1~to~+9.",
        5059001 => "Enchant.",
        41011 => "XP~Fly[15].",
        30301 => "FireBall[50].",
        10263 => "WaterElf[50].",
        80000 => "Golem[40].",
        10411 => "I~want~to~reconcile~with~this~guild.",
        _ => s,
    }
    .replace("TwinCity", "Twin City")
    .replace("atleast", "at least")
    .replace("Duputy", "Deputy")
    .replace("it's rank", "its rank")
    .replace("a Emerald", "an Emerald")
    .replace("a Intern", "an Intern")
    .replace("  ", " ")
}
// The client joins adjacent 101 rows verbatim. Keep spaces on the right fragment.
fn fragments(s: &str, count: usize) -> Result<Vec<&str>> {
    let mut parts = vec![s];
    while parts.len() < count {
        let (index, pos) = parts
            .iter()
            .enumerate()
            .flat_map(|(i, p)| {
                p.match_indices(' ')
                    .filter(|(j, _)| *j > 0)
                    .map(move |(j, _)| (i, j, j.min(p.len() - j)))
            })
            .max_by_key(|v| v.2)
            .map(|(i, j, _)| (i, j))
            .ok_or("Too few words")?;
        let (left, right) = parts[index].split_at(pos);
        parts[index] = left;
        parts.insert(index + 1, right);
    }
    Ok(parts)
}
fn dialog(a: &Action, b: &Action, id: u32) -> Result<String> {
    if a.kind != b.kind || !matches!(a.kind, 101..=103) {
        return Err(format!("Wrong action {id}").into());
    }
    let (p, _, s) = action_parts(a.kind, &a.param).ok_or("Invalid local operands")?;
    let (q, label, t) = action_parts(b.kind, &b.param).ok_or("Invalid reference operands")?;
    if (s == " 0") != (t == " 0") || p.split_whitespace().next() != q.split_whitespace().next() {
        return Err(format!("Different choice or input at {id}").into());
    }
    let body = wording(id, label);
    if a.kind != 101 && body.contains(' ') {
        return Err(format!("Space in label {id}").into());
    }
    Ok(format!("{p}{body}{s}"))
}
pub(crate) fn run(args: &[OsString]) -> Result<()> {
    let [base, reference, out] = args else {
        return Err("Expected baseline, reference and output".into());
    };
    let base = Path::new(base);
    let out = Path::new(out);
    let l = Graph::read(&base.join("cq.sql"), LOCAL)?;
    let e = Graph::read(&Path::new(reference).join("zf.sql"), ENGLISH)?;
    let pairs: Vec<Pair> =
        serde_json::from_str(include_str!("../../../../localization/dialog-pairs.json"))?;
    let mut changes = BTreeMap::new();
    for pair in &pairs {
        let [x, y] = pair.npc;
        let (left, right) = (l.reachable(x), e.reachable(y));
        for &[i, j] in pair.anchors.iter().chain(&pair.lines) {
            if !left.contains(&i) || !right.contains(&j) {
                return Err(format!(
                    "Unreachable from {x}/{y}: {i}/{j} {} {}",
                    left.contains(&i),
                    right.contains(&j)
                )
                .into());
            }
        }
        if pair.anchors.is_empty()
            || pair
                .anchors
                .iter()
                .any(|&[i, j]| !equivalent(&l.actions[&i], &e.actions[&j]))
        {
            return Err(format!("Behavior mismatch {x}/{y}").into());
        }
        let mut add = |source: &str, i: u32, j: u32, old: &str, new: &str| -> Result<()> {
            if !printable(new)
                || new.len() > if source == "cq_npc" { 15 } else { 127 }
                || format_codes(old) != format_codes(new)
            {
                return Err(format!("Invalid text {i}: {new}").into());
            }
            if old != new
                && changes
                    .insert(
                        (source.to_owned(), i),
                        Candidate {
                            source: source.into(),
                            key: i.to_string(),
                            english_id: j.to_string(),
                            old: old.into(),
                            new: new.into(),
                            evidence: format!(
                                "NPC {x}/{y}, reviewed operations {:?}",
                                pair.anchors
                            ),
                        },
                    )
                    .is_some()
            {
                return Err(format!("Duplicate {i}").into());
            }
            Ok(())
        };
        if pair.rename {
            add("cq_npc", x, y, &l.npcs[&x].0, &e.npcs[&y].0)?;
        }
        for &[i, j] in &pair.lines {
            let a = &l.actions[&i];
            let line = dialog(a, &e.actions[&j], i)?;
            let mut ids = vec![i];
            if a.kind == 101 {
                let mut next = a.next;
                while let Some(row) = l.actions.get(&next).filter(|r| r.kind == 101) {
                    if ids.contains(&next) {
                        return Err("Cyclic paragraph".into());
                    }
                    ids.push(next);
                    next = row.next;
                }
            }
            for (part, id) in fragments(&line, ids.len())?.into_iter().zip(ids) {
                add("cq_action", id, j, &l.actions[&id].param, part)?;
            }
        }
    }
    fs::create_dir(out)?;
    let rows: Vec<_> = changes.values().collect();
    export_patch(base, out, &rows, LOCAL, ENGLISH)?;
    println!(
        "{} NPC pairs, {} lines, {} changed fields",
        pairs.len(),
        pairs.iter().map(|p| p.lines.len()).sum::<usize>(),
        rows.len()
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_operands_and_spacing() {
        let row = |kind, param: &str| Action {
            kind,
            param: param.into(),
            next: 0,
            fail: 0,
            data: String::new(),
        };
        assert_eq!(
            dialog(
                &row(102, "Learn 30310"),
                &row(102, "FireBall[55]. 1015"),
                30301
            )
            .unwrap(),
            "FireBall[50]. 30310"
        );
        assert!(dialog(&row(102, "Cancel 0"), &row(102, "Accept 42"), 7).is_err());
        assert_eq!(
            dialog(&row(103, "15 91 Name"), &row(103, "15 9 New~name"), 9).unwrap(),
            "15 91 New~name"
        );
        let s = "What can I do for you?";
        assert_eq!(fragments(s, 5).unwrap().concat(), s);
        assert!(!equivalent(
            &row(1003, "1002 69 473"),
            &row(1003, "1002 555 960")
        ));
    }
}
