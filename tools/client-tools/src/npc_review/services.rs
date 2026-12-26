//! Static service inventory. Never replay tasks or export player tables.
use super::*;
use std::collections::BTreeSet;
use std::io::Write;

#[derive(Serialize)]
struct Service {
    table: &'static str,
    npc: Npc,
    route: &'static str,
    goods: usize,
    tasks: Vec<u32>,
    unresolved_tasks: Vec<u32>,
}

fn route(npc: &Npc, goods: usize, tasks: &[u32]) -> &'static str {
    match npc.kind {
        1 if goods > 0 => "shop",
        1 => "shop_without_goods",
        3 => "warehouse",
        5 => "beautician",
        6 => "artisan",
        10 if npc.map == 1038 => "guild_pole",
        15 => "guild_station",
        16 => "booth",
        19 => "dice",
        21 => "stake",
        22 => "magic_target",
        26 if npc.map == 1038 => "siege_gate",
        29 => "travel",
        _ if !tasks.is_empty() => "script",
        2 if npc.name == "Stake" => "stake",
        2 if npc.name == "MagicTarget" => "magic_target",
        _ => "unclassified",
    }
}

fn inventory(bytes: &[u8]) -> Result<Vec<Service>> {
    let mut goods = BTreeMap::<u32, usize>::new();
    for row in catalog(bytes, "cq_goods")? {
        *goods.entry(n(&row, "ownerid")?).or_default() += 1;
    }
    let mut task_ids = BTreeSet::new();
    for row in catalog(bytes, "cq_task")? {
        task_ids.insert(n(&row, "id")?);
    }
    let mut services = Vec::new();
    let mut seen = BTreeSet::new();
    for table in ["cq_npc", "cq_dynanpc"] {
        for row in catalog(bytes, table)? {
            if !row.contains_key("name") {
                return Err("Missing NPC name column".into());
            }
            let npc = native(&row)?;
            if !seen.insert((table, npc.id)) {
                return Err(format!("Duplicate {table} identity {}", npc.id).into());
            }
            let goods = if table == "cq_npc" {
                goods.get(&npc.id).copied().unwrap_or_default()
            } else {
                0
            };
            let mut tasks = Vec::new();
            for slot in 0..8 {
                let task = n(&row, &format!("task{slot}"))?;
                if task != 0 {
                    tasks.push(task);
                }
            }
            services.push(Service {
                table,
                route: route(&npc, goods, &tasks),
                npc,
                goods,
                unresolved_tasks: tasks
                    .iter()
                    .copied()
                    .filter(|id| !task_ids.contains(id))
                    .collect(),
                tasks,
            });
        }
    }
    services.sort_by_key(|s| (s.npc.map, s.npc.id, s.table));
    Ok(services)
}

pub(crate) fn run(args: &[OsString]) -> Result<()> {
    let [source, output] = args else {
        return Err("npc-services <cq.sql> <new-private-report.json>".into());
    };
    let bytes = read(Path::new(source))?;
    let services = inventory(&bytes)?;
    let report = serde_json::json!({
        "source_sha256": sha(&bytes),
        "scope": "Configured NPCs. Availability requires a live check. Dynamic identities can change.",
        "services": services,
    });
    let mut file = fs::File::create_new(output)?;
    file.write_all(&serde_json::to_vec_pretty(&report)?)?;
    println!("{} configured NPCs", services.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQL: &str = "INSERT INTO cq_goods (ownerid) VALUES (4),(4);
INSERT INTO cq_task (id) VALUES (8);
INSERT INTO cq_dynanpc (id,name,lookface,mapid,cellx,celly,type,task0,task1,task2,task3,task4,task5,task6,task7) VALUES (4,'Gate',277,1038,223,177,26,8,0,0,0,0,0,0,0);
INSERT INTO cq_npc (id,name,lookface,mapid,cellx,celly,type,task0,task1,task2,task3,task4,task5,task6,task7) VALUES (4,'Shop',10,2,1,2,1,0,0,0,0,0,0,0,0),(3,'Guide',10,1,2,3,2,8,0,0,0,0,0,0,9);";

    #[test]
    fn links_goods_and_late_slots_without_assuming_availability() {
        let rows = inventory(SQL.as_bytes()).unwrap();
        assert_eq!(rows[0].tasks, [8, 9]);
        assert_eq!(rows[0].unresolved_tasks, [9]);
        assert_eq!(rows[1].goods, 2);
        assert_eq!(rows[1].route, "shop");
        assert_eq!(route(&rows[1].npc, 0, &[]), "shop_without_goods");
        assert_eq!(rows[2].goods, 0);
        assert_eq!(rows[2].route, "siege_gate");
    }

    #[test]
    fn rejects_invalid_references_and_duplicate_npc_ids() {
        for broken in [
            SQL.replace("task7", "extra"),
            SQL.replace("(3,", "(4,"),
            SQL.replace(",9);", ",-1);"),
        ] {
            assert!(inventory(broken.as_bytes()).is_err());
        }
    }
}
