//! Read-only hints. All options, costs and outcomes belong to the NPC scripts.
use sandbox_net::state::Snapshot;

// [level, strength, agility, vitality, spirit]. Zero skips the comparison.
fn minimum(npc: u32, job: u8) -> Option<[u64; 5]> {
    Some(match (npc, job) {
        (10022, 10) | (10001, 20) => [15, 28, 10, 10, 0],
        (10022, 11) => [40, 60, 25, 25, 0],
        (10022, 12) => [70, 110, 42, 45, 0],
        (10022, 13) => [100, 155, 60, 92, 0],
        (10022, 14) => [110, 170, 65, 100, 0],
        (10001, 21) => [40, 80, 25, 0, 0],
        (10001, 22) => [70, 140, 45, 0, 0],
        (10001, 23) => [100, 205, 60, 0, 0],
        (10001, 24) => [110, 225, 65, 0, 0],
        (400, 40) => [15, 12, 35, 0, 0],
        (400, 41) => [40, 25, 90, 0, 0],
        (400, 42) => [70, 45, 150, 0, 0],
        (400, 43) => [100, 60, 215, 0, 0],
        (400, 44) => [0, 68, 235, 0, 0],
        (10000, 100) => [15, 0, 10, 0, 25],
        (10000, 101) => [40, 0, 25, 0, 80],
        (10000, 132 | 142) => [70, 0, 45, 0, 140],
        (10000, 133 | 143) => [100, 0, 60, 0, 205],
        (10000, 134 | 144) => [110, 0, 65, 0, 225],
        _ => return None,
    })
}

fn promotion(req: [u64; 5], stat: impl Fn(u32) -> Option<u64>) -> String {
    let mut missing = Vec::new();
    for ((key, name), need) in [
        (13, "Level"),
        (16, "Strength"),
        (17, "Agility"),
        (15, "Vitality"),
        (14, "Spirit"),
    ]
    .into_iter()
    .zip(req)
    {
        if need == 0 {
            continue;
        }
        match stat(key) {
            Some(value) if value >= need => {}
            Some(value) => missing.push(format!("{name} {value}/{need}")),
            None => missing.push(format!("{name} ?/{need}")),
        }
    }
    if missing.is_empty() {
        String::new()
    } else {
        format!("\nPromotion requirements: {}", missing.join(", "))
    }
}

fn moon_box(id: u32) -> bool {
    matches!(id,721020..=721025|721030..=721035|721040..=721043|721051..=721055|721061..=721065|721080..=721084|721090)
}
fn rebirth(job: u8, second: bool, level: u8, free: usize) -> String {
    let required = if !second && job == 135 { 110 } else { 120 };
    let slots = if second {
        format!("{free}/1 free slots")
    } else {
        format!("{free} free slots (2 blessed, 3 ordinary)")
    };
    let rank = if matches!(job, 15 | 25 | 45 | 135 | 145) {
        "Final promotion complete."
    } else {
        "Final promotion required."
    };
    format!("{rank} Level {level}/{required}, {slots}.")
}

fn house_price(cost: u64, silver: Option<u64>) -> String {
    let price = crate::currency::text(cost);
    match silver {
        Some(held) if held < cost => format!(
            "{price} silver ({} short)",
            crate::currency::text(cost - held)
        ),
        _ => format!("{price} silver"),
    }
}

#[test]
fn housing_shortfalls_use_only_known_silver() {
    assert_eq!(house_price(300000, None), "300,000 silver");
    assert_eq!(house_price(300000, Some(300000)), "300,000 silver");
    assert_eq!(
        house_price(500000, Some(300000)),
        "500,000 silver (200,000 short)"
    );
}

pub(super) fn describe(npc: u32, s: &Snapshot, name: impl Fn(u32) -> String) -> String {
    let job = s.character.profession;
    let stat = |k| s.attributes.get(&k).copied();
    let item = |kind: u32| {
        let have = s
            .items
            .iter()
            .filter(|i| i.slot == 0 && i.kind == kind)
            .count();
        format!("{} {have}/1", name(kind))
    };
    let free = 40usize.saturating_sub(s.items.iter().filter(|i| i.slot == 0).count());
    match (npc, stat(23)) {
        (1550, _) => {
            let held = |id| {
                s.items
                    .iter()
                    .filter(|i| i.slot == 0 && i.kind == id)
                    .count()
            };
            format!(
                "\nIn your bag\n{} {}/12, {} {}/7",
                name(1088000),
                held(1088000),
                name(1200006),
                held(1200006)
            )
        }
        (30156, _) => format!(
            "\nBuy: {}, {}.\nUpgrade: {}, {}.",
            item(721170),
            house_price(300000, stat(4)),
            item(721174),
            house_price(500000, stat(4))
        ),
        (390, _) => {
            "\nMarriage requires level 20. For divorce, visit Stars in Market (73, 173).".into()
        }
        (600055, _) => format!("\nDivorce requires {}, {}.", item(1088001), item(1088002)),
        (300500, Some(0)) => format!(
            "\nFirst rebirth: {}. {}",
            item(721259),
            rebirth(job, false, s.character.level, free)
        ),
        (3600, Some(1)) => format!(
            "\nSecond rebirth: {}",
            rebirth(job, true, s.character.level, free)
        ),
        _ => {
            let Some(req) = minimum(npc, job) else {
                return String::new();
            };
            let mut text = promotion(req, stat);
            if req[0] == 70 {
                text.push_str(&format!("\nPromotion item: {}", item(1080001)));
            }
            if req[0] == 100 {
                text.push_str(&format!("\nPromotion item: {}", item(1088001)));
            }
            if matches!(job, 14 | 24 | 44 | 134 | 144) {
                let have = s
                    .items
                    .iter()
                    .filter(|i| i.slot == 0 && moon_box(i.kind))
                    .count();
                text.push_str(&format!("\nPromotion item: Moon Box {have}/1"));
            }
            text
        }
    }
}

#[test]
fn rebirth_paths_and_moon_box_families() {
    for job in [15, 25, 45, 135, 145] {
        assert!(rebirth(job, true, 119, 1).contains("complete. Level 119/120, 1/1"));
    }
    assert!(rebirth(135, false, 110, 3).contains("110/110, 3 free slots (2 blessed, 3 ordinary)"));
    assert!(rebirth(134, false, 110, 2).contains("required. Level 110/120"));
    assert_eq!((721000..721100).filter(|&k| moon_box(k)).count(), 32);
    assert!(moon_box(721080) && !moon_box(721050));
}
#[test]
fn promotion_only_lists_missing_received_stats() {
    let req = minimum(10022, 10).unwrap();
    assert_eq!(promotion(req, |_| Some(28)), "");
    assert_eq!(
        promotion(req, |k| match k {
            13 => Some(14),
            16 => Some(27),
            17 => Some(10),
            _ => None,
        }),
        "\nPromotion requirements: Level 14/15, Strength 27/28, Vitality ?/10"
    );
    assert_eq!(minimum(10001, 10), None);
    assert_eq!(minimum(400, 44), Some([0, 68, 235, 0, 0]));
    assert_eq!(minimum(10000, 134), minimum(10000, 144));
    assert_eq!(
        promotion(minimum(10000, 100).unwrap(), |k| (k != 14).then_some(15)),
        "\nPromotion requirements: Spirit ?/25"
    );
}
