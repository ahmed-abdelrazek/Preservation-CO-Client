//! Input checks shared by the crafting UI and the session. MsgServer 0x46ad54.
use crate::packet::ItemInfo;
type Check = Result<(), &'static str>;

fn category(kind: u32) -> Option<u8> {
    Some(match kind / 10_000 {
        11 | 14 => 1,
        12 => 2,
        13 => 3,
        15 => 7,
        16 => 8,
        18 | 19 => 11,
        40..=49 => 4,
        50..=59 => 5,
        90..=99 => 6,
        _ => return None,
    })
}

/// MsgServer 0x4286c1 admits equipment categories 1 through 8.
pub fn enchantable(kind: u32) -> bool {
    matches!(category(kind), Some(1..=8))
}
#[test]
fn enchantment_excludes_garments_and_materials() {
    for kind in [
        110009, 120009, 130009, 420239, 500009, 900009, 150009, 160009,
    ] {
        assert!(enchantable(kind));
    }
    for kind in [180009, 190009, 700013, 730001, 1000000] {
        assert!(!enchantable(kind));
    }
}
pub fn usable(item: &ItemInfo, main: bool) -> Check {
    if item.suspicious() {
        return Err("Suspicious items cannot be composed.");
    }
    if !main && item.locked() {
        return Err("This equipment is locked. It can't be composed as a minor item.");
    }
    if main && (item.raw[28] >= 9 || category(item.kind).is_none()) {
        return Err("This item can't be composed!");
    }
    Ok(())
}

pub fn gem_slots(main: &ItemInfo) -> usize {
    match (main.raw[28], category(main.kind)) {
        (5..=8, Some(4 | 5)) => 2,
        (5..=8, Some(_)) => 1,
        _ => 0,
    }
}

// 0x46ad54 treats 421 and 500 as special main weapons. Stones bypass
// the equipment family checks. Non-weapons must match the subtype.
fn compatible(main: u32, minor: u32) -> bool {
    let group = category(main);
    if group.is_none() || group != category(minor) {
        return false;
    }
    let family = |kind: u32| kind % 1_000_000 / 1000;
    match (group, family(main)) {
        (Some(4), 421) | (Some(5), 500) => family(main) == family(minor),
        (Some(4 | 5), _) => true,
        _ => family(main) == family(minor),
    }
}
#[test]
fn composition_subtypes_follow_the_main_item() {
    assert!(compatible(130009, 130008));
    assert!(!compatible(130009, 131009));
    assert!(!compatible(421077, 420239));
    assert!(!compatible(500067, 510067));
    assert!(compatible(500067, 500009));
    assert!(compatible(420239, 480239));
    assert!(!compatible(420239, 510067));
}

pub fn validate_minor(main: &ItemInfo, item: &ItemInfo) -> Check {
    usable(item, false)?;
    let plus = main.raw[28];
    let level = if (730_001..=730_008).contains(&item.kind) {
        (item.kind - 730_000) as u8
    } else {
        if !compatible(main.kind, item.kind) {
            return Err("Items of different types can't be composed!");
        }
        item.raw[28]
    };
    if level < plus.max(1) {
        return Err(
            "Each minor item must be at least +1 and match or exceed the main item's bonus.",
        );
    }
    Ok(())
}

pub fn validate(items: &[ItemInfo], ids: &[u32]) -> Check {
    let find = |id: u32| {
        items
            .iter()
            .find(|i| i.identity == id && i.slot == 0 && id != 0)
            .ok_or("Select an item in your inventory.")
    };
    let main = find(*ids.first().ok_or("Please put in the main element!")?)?;
    usable(main, true)?;
    let count = 3 + gem_slots(main);
    if ids.len() != count {
        return Err(match count {
            3 => "Please put in two minor elements!",
            4 => "Please put in one gem to compose!",
            _ => "Please put in two gems to compose!",
        });
    }
    for (n, &id) in ids.iter().enumerate().skip(1) {
        if ids[..n].contains(&id) {
            return Err("Select distinct items in your inventory.");
        }
        let item = find(id)?;
        if n > 2 {
            usable(item, false)?;
            if !super::is_gem(item.kind) {
                return Err("The minor elements must be gems!");
            }
            continue;
        }
        validate_minor(main, item)?;
    }
    Ok(())
}

#[test]
fn composition_preserves_locked_main_and_rejects_unsafe_materials() {
    let mut bag = Vec::new();
    for (kind, plus) in [
        (420239, 5),
        (420239, 5),
        (730005, 0),
        (700013, 0),
        (700023, 0),
    ] {
        let mut raw = [0; 44];
        raw[28] = plus;
        bag.push(ItemInfo {
            kind,
            identity: bag.len() as u32 + 1,
            mode: 1,
            slot: 0,
            color: 0,
            raw,
        });
    }
    let ids = [1, 2, 3, 4, 5];
    bag[0].raw[38] = 1;
    assert!(validate(&bag, &ids).is_ok());
    assert!(validate(&bag, &ids[..4]).is_err());
    for i in 1..5 {
        bag[i].raw[38] = 3;
        assert!(validate(&bag, &ids).is_err());
        bag[i].raw[38] = 0;
    }
    bag[1].kind = 130009;
    assert!(validate(&bag, &ids).is_err());
    bag[0].kind = 130009;
    assert!(validate(&bag, &ids[..4]).is_ok());
    bag[1].raw[28] = 4;
    assert!(validate(&bag, &ids[..4]).is_err());
    bag[0].raw[28] = 9;
    assert!(usable(&bag[0], true).is_err());
}
