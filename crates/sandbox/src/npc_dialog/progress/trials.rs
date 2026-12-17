//! The server owns stc(61,*). Inventory can show ingredients, never the current stage.
use super::{ItemInfo, count, exchange};

pub(super) fn supports(npc: u32) -> bool {
    matches!(npc,3601..=3603 | 3605..=3609)
}

pub(super) fn describe(npc: u32, items: &[ItemInfo], name: &impl Fn(u32) -> String) -> String {
    let held = |id| count(items, exchange(id, id, 1, 0));
    let (boss, materials): (&str, &[u32]) = match npc {
        3601 => {
            let mut text = String::new();
            for (id, x, y) in [(722721, 883, 447), (722728, 920, 929), (722730, 715, 744)] {
                if held(id) > 0 {
                    text.push_str(&format!("\nUse {} at ({x}, {y}).", name(id)));
                }
            }
            return text;
        }
        3602 => {
            return "\nRedLeaf's trial requires 40,000 points. Then visit Smokey at (611, 638)."
                .into();
        }
        3603 if held(722727) > 0 => {
            return format!(
                "\nAt stage 3, take {} to the Puyo Seal at (331, 340).",
                name(722727)
            );
        }
        3603 => return "\nSmokey's trial has nine steps. At stage 3, find the Puyo Seal key and return to Smokey.".into(),
        3605 => ("HillSpirit", &[722723, 722724, 722725]),
        3606 => ("SwiftDevil", &[722723, 722724, 722725, 722721]),
        3607 => ("Banshee", &[722723, 722724, 722725, 722728]),
        3608 => ("Puyo", &[722727]),
        3609 => ("CleansingDevil", &[722730]),
        _ => return String::new(),
    };
    let stage = if npc == 3608 {
        "stage 3"
    } else {
        // 5031743, 5031803, 5031863 and 5031923 route >= 1 to refusal.
        "stage 0"
    };
    let mut text = format!(
        "\nRequires level 120, one rebirth and {stage}.\nSummoning {boss} consumes one of each. In your bag"
    );
    for &id in materials {
        text.push_str(&format!("\n{} {}/1", name(id), held(id)));
    }
    text
}

#[test]
fn seals_follow_bag_changes_without_claiming_completion() {
    let mut item = ItemInfo {
        identity: 1,
        kind: 722721,
        slot: 4,
        color: 3,
        raw: [0; 44],
        mode: 1,
    };
    let show = |npc, item| describe(npc, &[item], &|id| id.to_string());
    assert!(show(3606, item.clone()).contains("722721 0/1"));
    item.slot = 0;
    assert!(show(3606, item.clone()).contains("722721 1/1"));
    assert!(show(3601, item.clone()).contains("(883, 447)"));
    for (npc, boss, material) in [
        (3605, "HillSpirit", 722723),
        (3607, "Banshee", 722728),
        (3608, "Puyo", 722727),
        (3609, "CleansingDevil", 722730),
    ] {
        item.kind = material;
        let hint = show(npc, item.clone());
        assert!(hint.contains(boss) && hint.contains(&format!("{material} 1/1")));
        assert!(!hint.contains("722721"));
    }
    assert!(show(3603, item.clone()).contains("nine steps"));
    for npc in [3605, 3606, 3607, 3609] {
        assert!(show(npc, item.clone()).contains("stage 0"));
    }
    assert!(show(3608, item).contains("stage 3"));
}
