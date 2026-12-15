use super::*;
pub(super) fn catalog_rows(bytes: &[u8]) -> Result<Vec<Row>> {
    catalog(bytes, "cq_user")
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Relocation {
    pub id: u32,
    pub account: u32,
    pub map: u32,
    pub old_x: u32,
    pub old_y: u32,
    pub new_x: u32,
    pub new_y: u32,
    pub anchor_npc: u32,
}
pub(super) fn users(bytes: &[u8]) -> Result<BTreeMap<u32, Row>> {
    let mut result = BTreeMap::new();
    for row in catalog(bytes, "cq_user")? {
        if result.insert(n(&row, "id")?, row).is_some() {
            return Err("Duplicate player ID".into());
        }
    }
    Ok(result)
}
pub(crate) fn relocations(root: &Path, sql: &[u8]) -> Result<Vec<Relocation>> {
    let (plan, _) = load_plan(root)?;
    let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
    let catalog = sandbox_data::map::GameMapCatalog::parse(&assets.read("ini/GameMap.dat")?)?;
    let record = catalog.get(1036).ok_or("Original Market missing")?;
    let map = sandbox_data::map::DMap::parse(&assets.read(record.dmap_path.as_str())?)?;
    let mut result = Vec::new();
    for (id, row) in users(sql)? {
        if n(&row, "recordmap_id")? != 1036 {
            continue;
        }
        let x = n(&row, "recordx")?;
        let y = n(&row, "recordy")?;
        if map.cell(x, y).is_some_and(|c| c.access == 0) {
            continue;
        }
        if id != 4983955 || n(&row, "account_id")? != 3 {
            return Err("Another saved Market character needs explicit position review".into());
        }
        let anchor = plan
            .entries
            .iter()
            .filter(|e| e.before.map == 1036 && e.after.map == 1036 && e.before.kind != 16)
            .min_by_key(|e| {
                (
                    x.abs_diff(e.before.x).max(y.abs_diff(e.before.y)),
                    e.before.id,
                )
            })
            .ok_or("Missing safe Market anchor")?;
        let desired_x = i64::from(anchor.after.x) + i64::from(x) - i64::from(anchor.before.x);
        let desired_y = i64::from(anchor.after.y) + i64::from(y) - i64::from(anchor.before.y);
        let mut target = None;
        'search: for radius in 0i64..=18 {
            for px in desired_x - radius..=desired_x + radius {
                for py in desired_y - radius..=desired_y + radius {
                    if px < 0 || py < 0 {
                        continue;
                    }
                    let (px, py) = (px as u32, py as u32);
                    if map.cell(px, py).is_some_and(|c| c.access == 0)
                        && !plan
                            .entries
                            .iter()
                            .any(|e| position(&e.after) == (1036, px, py))
                    {
                        target = Some((px, py));
                        break 'search;
                    }
                }
            }
        }
        let (new_x, new_y) = target.ok_or("No verified nearby Market spawn tile")?;
        result.push(Relocation {
            id,
            account: 3,
            map: 1036,
            old_x: x,
            old_y: y,
            new_x,
            new_y,
            anchor_npc: anchor.before.id,
        });
    }
    Ok(result)
}
pub(crate) type RelocationSql = (Vec<Relocation>, String, String, String);
pub(crate) fn relocation_sql(root: &Path, sql: &[u8]) -> Result<RelocationSql> {
    let moves = relocations(root, sql)?;
    let rows = users(sql)?;
    let (mut before, mut after, mut updates) = (String::new(), String::new(), String::new());
    for r in &moves {
        let row = &rows[&r.id];
        let name = match &row["name"] {
            Value::Bytes(b) => hex(b),
            _ => return Err("Missing requested player name".into()),
        };
        let base = format!(
            "id={} AND account_id={} AND HEX(name)='{}' AND recordmap_id={}",
            r.id, r.account, name, r.map
        );
        let old = format!("{base} AND recordx={} AND recordy={}", r.old_x, r.old_y);
        let new = format!("{base} AND recordx={} AND recordy={}", r.new_x, r.new_y);
        before += &format!("SELECT COUNT(*) FROM cq_user WHERE {old};\n");
        after += &format!("SELECT COUNT(*) FROM cq_user WHERE {new};\n");
        updates += &format!(
            "UPDATE cq_user SET recordx={},recordy={} WHERE {old};\n",
            r.new_x, r.new_y
        );
    }
    Ok((moves, before, after, updates))
}
pub(crate) fn verify_player_changes(
    root: &Path,
    original: &[u8],
    after: &[u8],
    declared: &serde_json::Value,
) -> Result<usize> {
    let expected_moves = relocations(root, original)?;
    let moves: Vec<Relocation> = if declared.is_null() {
        Vec::new()
    } else {
        serde_json::from_value(declared.clone())?
    };
    if moves != expected_moves {
        return Err("Market player repair differs from the bounded original-map migration".into());
    }
    let mut expected = users(original)?;
    for r in &moves {
        let row = expected
            .get_mut(&r.id)
            .ok_or("Requested Market character missing")?;
        row.insert(
            "recordx".into(),
            Value::Bytes(r.new_x.to_string().into_bytes()),
        );
        row.insert(
            "recordy".into(),
            Value::Bytes(r.new_y.to_string().into_bytes()),
        );
    }
    if expected != users(after)? {
        return Err("Market migration changed player data beyond reviewed position fields".into());
    }
    Ok(moves.len())
}
