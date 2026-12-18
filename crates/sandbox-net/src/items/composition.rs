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
    if main && category(item.kind).is_none() {
        return Err("This item can't be composed!");
    }
    if main && item.raw[28] >= 9 {
        return Err(if item.raw[28] < 12 {
            "For +10 through +12, equip the item and talk to WuxingOven at level 130."
        } else {
            "This item has reached the maximum bonus."
        });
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

/// Repeat the 1009 service checks after inventory updates between clicks and writes.
fn current_upgrade(bag: &[ItemInfo], action: super::Action) -> bool {
    let find = |id| {
        bag.iter()
            .find(|i| i.identity == id && id != 0 && i.slot == 0 && !i.suspicious())
    };
    let (Some(equip), Some(material)) = (find(action.identity), find(action.parameter)) else {
        return false;
    };
    if equip.identity == material.identity {
        return false;
    }
    match action.kind {
        19 | 20 => {
            let level = action.kind == 20;
            super::improvement_level(material.kind) == Some(level)
                && (!level || enchantable(equip.kind))
                && u16::from_le_bytes([equip.raw[12], equip.raw[13]]) / 100
                    >= u16::from_le_bytes([equip.raw[14], equip.raw[15]]) / 100
        }
        28 => enchantable(equip.kind) && super::is_gem(material.kind),
        _ => false,
    }
}

/// Recheck queued crafting requests against the latest bag before writing.
pub(crate) fn current_request(bag: &[ItemInfo], bytes: &[u8]) -> bool {
    let (offset, count) = match crate::packet::word(bytes, 2) {
        Ok(1009) => return super::Action::decode(bytes).is_ok_and(|a| current_upgrade(bag, a)),
        Ok(2036) if bytes.len() >= 8 && bytes[4] == 0 => (8, usize::from(bytes[5])),
        Ok(1028) if bytes.len() >= 12 && bytes[8..10] == [0, 0] => {
            (12, usize::from(u16::from_le_bytes([bytes[10], bytes[11]])))
        }
        _ => return false,
    };
    if !(1..=20).contains(&count) || bytes.len() != offset + count * 4 {
        return false;
    }
    let ids: Vec<_> = bytes[offset..]
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_le_bytes)
        .collect();
    if offset == 8 {
        return validate(bag, &ids).is_ok();
    }
    ids.iter().enumerate().all(|(i, id)| {
        *id != 0
            && !ids[..i].contains(id)
            && bag.iter().any(|item| {
                item.identity == *id && item.slot == 0 && !item.suspicious() && item.raw[28] == 0
            })
    })
}

#[test]
fn queued_upgrades_recheck_equipment_material_and_durability() {
    let item = |identity, kind| ItemInfo {
        identity,
        kind,
        mode: 1,
        slot: 0,
        color: 0,
        raw: [0; 44],
    };
    let mut bag = [item(1, 160249), item(2, 1088000)];
    let quality = super::improve_quality(1, 2);
    let level = super::upgrade_level(1, 2);
    let enchant = super::enchant(1, 2);
    assert!(current_request(&bag, &quality));
    assert!(!current_request(&bag, &level));
    bag[1].kind = 1088002;
    assert!(current_request(&bag, &level));
    assert!(!current_request(&bag, &quality));
    bag[0].raw[14..16].copy_from_slice(&1000u16.to_le_bytes());
    assert!(!current_request(&bag, &level));
    bag[1].kind = 700013;
    assert!(current_request(&bag, &enchant));
    bag[1].slot = 4;
    assert!(!current_request(&bag, &enchant));
    assert!(!current_request(&bag[..1], &enchant));
    bag[0].raw[28] = 9;
    assert!(usable(&bag[0], true).unwrap_err().contains("WuxingOven"));
    bag[0].raw[28] = 12;
    assert!(usable(&bag[0], true).unwrap_err().contains("maximum"));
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
    let request = super::compose_items(&ids).unwrap();
    assert!(current_request(&bag, &request));
    assert!(!current_request(&bag[..4], &request));
    assert!(!current_request(&bag, &request[..24]));
    let fuse = super::fuse_items(35016, &[4, 5]).unwrap();
    assert!(current_request(&bag, &fuse));
    bag[4].slot = 1;
    assert!(!current_request(&bag, &fuse));
    bag[4].slot = 0;
    bag[0].raw[38] = 1;
    assert!(validate(&bag, &ids).is_ok());
    assert!(validate(&bag, &ids[..4]).is_err());
    for i in 1..5 {
        bag[i].raw[38] = 3;
        assert!(!current_request(&bag, &request));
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
