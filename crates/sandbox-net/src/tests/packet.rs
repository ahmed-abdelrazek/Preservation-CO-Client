use super::*;

#[test]
fn legacy_wire_never_silently_replaces_future_unicode_input() {
    for text in ["مرحبا", "👋🏽", "👨‍👩‍👧‍👦", "🇪🇬"] {
        assert!(legacy(text).is_err());
        assert!(crate::dialog::answer(1, text, 127).is_err());
    }
    let bytes = legacy("中文").unwrap();
    assert_eq!(self::text(&bytes).unwrap(), "中文");
    assert_eq!(legacy("admin").unwrap(), b"admin");
}
fn unhex(text: &str) -> Vec<u8> {
    text.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
        .collect()
}
#[test]
fn named_market_booth_has_a_packed_name_and_one_allocation_byte() {
    let mut raw = vec![0; 29];
    raw[0] = 29;
    raw[2..4].copy_from_slice(&2030_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&9001_u32.to_le_bytes());
    raw[12..14].copy_from_slice(&406_u16.to_le_bytes());
    raw[14] = 14;
    raw[18..20].copy_from_slice(&[1, 8]);
    raw[20..28].copy_from_slice(b"Test[PM]");
    raw[28] = 0xab;
    let npc = NpcInfo::decode(&raw).unwrap();
    assert_eq!(npc.name.as_deref(), Some("Test[PM]"));
    assert_eq!(npc.raw, raw);
    raw[19] = 9;
    assert!(NpcInfo::decode(&raw).is_err());
    raw[19] = 8;
    raw[14] = 16;
    assert!(NpcInfo::decode(&raw).is_err());
}

#[test]
fn native_npc_strings_begin_at_19_and_require_exact_bounds() {
    let mut raw = vec![0; 25];
    raw[..2].copy_from_slice(&25_u16.to_le_bytes());
    raw[2..4].copy_from_slice(&2030_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&968_u32.to_le_bytes());
    raw[8..10].copy_from_slice(&437_u16.to_le_bytes());
    raw[10..12].copy_from_slice(&444_u16.to_le_bytes());
    raw[12..14].copy_from_slice(&76_u16.to_le_bytes());
    raw[18] = 0xab; // Unknown byte is not a string count.
    raw[19] = 1;
    raw[20] = 4;
    raw[21..].copy_from_slice(b"Shop");
    let npc = NpcInfo::decode(&raw).unwrap();
    assert_eq!(
        (npc.identity, npc.x, npc.y, npc.lookface),
        (968, 437, 444, 76)
    );
    assert_eq!(npc.name.as_deref(), Some("Shop"));
    assert_eq!(npc.raw, raw);
    for end in 0..raw.len() {
        assert!(NpcInfo::decode(&raw[..end]).is_err());
    }
    raw[19] = 2;
    assert!(NpcInfo::decode(&raw).is_err());
    raw[19] = 1;
    raw[20] = 3;
    assert!(NpcInfo::decode(&raw).is_err());
    raw[20] = 4;
    raw[21] = 0;
    assert!(NpcInfo::decode(&raw).is_err());
}
#[test]
fn native_greetings_and_user_info_match_independent_fixtures() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../../tools/protocol/vectors.json")).unwrap();
    for vector in fixture["vectors"].as_array().unwrap() {
        let plain = unhex(
            vector["directions"][0]["bootstrapPlainHex"]
                .as_str()
                .unwrap(),
        );
        let hello = greeting(&plain).unwrap();
        assert_eq!(hello.prime, vector["primeHex"]);
        assert_eq!(hello.public, vector["serverPublicHex"]);
        for end in 0..plain.len() {
            assert!(greeting(&plain[..end]).is_err());
        }
        let info = unhex(vector["directions"][0]["packetsHex"][0].as_str().unwrap());
        let info = user_info(&info).unwrap();
        assert_eq!(info.name, "Hero");
        assert_eq!(info.identity, 0x12345678);
        assert_eq!(info.level, 130);
    }
}
#[test]
fn fragmented_frames_require_directional_footer_and_correct_size() {
    let bytes = b"\x06\x00\xed\x03hiTQServer";
    for end in 0..bytes.len() {
        assert!(frame(&bytes[..end], b"TQServer").unwrap().is_none());
    }
    assert_eq!(frame(bytes, b"TQServer").unwrap(), Some(bytes.len()));
    assert!(frame(bytes, b"TQClient").is_err());
    assert!(frame(b"\x01\0\0\0", b"TQServer").is_err());
}
#[test]
fn extended_prize_notice_is_not_a_movement_action() {
    let mut b = [
        28, 0, 242, 3, 0, 0, 0, 0, 42, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 1, 0, 242, 0, 0, 0, 0, 0,
    ];
    assert!(Action::lottery_notice(&b, 42));
    assert!(Action::decode(&b).is_err());
    assert!(!Action::lottery_notice(&b, 43));
    assert!(!Action::lottery_notice(&b[..24], 42));
    b[22] = 86;
    assert!(!Action::lottery_notice(&b, 42));
}

#[test]
fn lottery_notification_needs_a_matching_owned_add() {
    let mut s = crate::state::State::default();
    let mut b = [0u8; 48];
    b[..17].copy_from_slice(&[
        44, 0, 240, 3, 149, 195, 11, 0, 98, 174, 10, 0, 199, 0, 199, 0, 1,
    ]);
    b[40] = 3;
    let add = ItemInfo::decode(&b[..44]).unwrap();
    b[0] = 48;
    b[16] = 3;
    b[20..24].fill(0xab);
    b[40..42].fill(0xcd);
    assert!(!s.lottery_duplicate(&b));
    s.item(add).unwrap();
    assert!(s.lottery_duplicate(&b));
    assert!(ItemInfo::decode(&b).is_err());
    for index in [0, 2, 4, 8, 12, 16, 18] {
        let mut changed = b;
        changed[index] ^= 1;
        assert!(!s.lottery_duplicate(&changed));
    }
    assert!(!s.lottery_duplicate(&b[..44]));
}

#[test]
fn native_item_payload_keeps_full_identity_slot_dye_and_unknown_bytes() {
    let mut bytes = [0xab; 44];
    bytes[..2].copy_from_slice(&44_u16.to_le_bytes());
    bytes[2..4].copy_from_slice(&1008_u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&0xfedcba98_u32.to_le_bytes());
    bytes[8..12].copy_from_slice(&480339_u32.to_le_bytes());
    bytes[16] = 1;
    bytes[18] = 4;
    bytes[40..42].copy_from_slice(&3_u16.to_le_bytes());
    let item = ItemInfo::decode(&bytes).unwrap();
    assert_eq!(
        (item.identity, item.kind, item.mode, item.slot, item.color),
        (0xfedcba98, 480339, 1, 4, 3)
    );
    assert_eq!(item.raw, bytes);
    for end in 0..bytes.len() {
        assert!(ItemInfo::decode(&bytes[..end]).is_err());
    }
    let mut extended = bytes.to_vec();
    extended.extend_from_slice(&[0; 8]);
    extended[..2].copy_from_slice(&52_u16.to_le_bytes());
    assert!(ItemInfo::decode(&extended).is_err());
    bytes[2..4].copy_from_slice(&1009_u16.to_le_bytes());
    assert!(ItemInfo::decode(&bytes).is_err());
}

#[test]
fn crafting_packets_match_native_wire_layouts() {
    let improve = crate::items::improve_quality(100, 200);
    assert_eq!(improve.len(), 24);
    assert_eq!(u16::from_le_bytes([improve[2], improve[3]]), 1009);
    assert_eq!(u32::from_le_bytes(improve[4..8].try_into().unwrap()), 100);
    assert_eq!(u32::from_le_bytes(improve[8..12].try_into().unwrap()), 200);
    assert_eq!(u16::from_le_bytes([improve[12], improve[13]]), 19);

    let uplevel = crate::items::upgrade_level(100, 201);
    assert_eq!(u16::from_le_bytes([uplevel[12], uplevel[13]]), 20);

    let enchant = crate::items::enchant(100, 202);
    assert_eq!(u16::from_le_bytes([enchant[12], enchant[13]]), 28);

    let fuse = crate::items::fuse_items(35016, &[11, 22, 33]).unwrap();
    assert_eq!(fuse.len(), 24);
    assert_eq!(u16::from_le_bytes([fuse[0], fuse[1]]), 24);
    assert_eq!(u16::from_le_bytes([fuse[2], fuse[3]]), 1028);
    assert_eq!(u32::from_le_bytes(fuse[4..8].try_into().unwrap()), 35016);
    assert_eq!(u16::from_le_bytes([fuse[8], fuse[9]]), 0);
    assert_eq!(u16::from_le_bytes([fuse[10], fuse[11]]), 3);
    assert_eq!(u32::from_le_bytes(fuse[12..16].try_into().unwrap()), 11);
    assert_eq!(u32::from_le_bytes(fuse[16..20].try_into().unwrap()), 22);
    assert_eq!(u32::from_le_bytes(fuse[20..24].try_into().unwrap()), 33);
    assert!(crate::items::fuse_items(35016, &[]).is_err());
    assert!(crate::items::fuse_items(35016, &[11, 0]).is_err());
    assert!(crate::items::fuse_items(35016, &[11, 22, 11]).is_err());

    let compose = crate::items::compose_items(&[1, 2, 3]).unwrap();
    assert_eq!(compose.len(), 20);
    assert_eq!(u16::from_le_bytes([compose[0], compose[1]]), 20);
    assert_eq!(u16::from_le_bytes([compose[2], compose[3]]), 2036);
    assert_eq!(compose[4], 0);
    assert_eq!(compose[5], 3);
    assert_eq!(u32::from_le_bytes(compose[8..12].try_into().unwrap()), 1);
    assert!(crate::items::compose_items(&[1, 2]).is_err());
    assert!(crate::items::compose_items(&[1, 2, 3, 4, 4]).is_err());
    assert!(crate::items::compose_items(&[1, 2, 3, 0]).is_err());
    for count in [4, 5] {
        let ids = [51u32, 52, 53, 54, 55];
        let packet = crate::items::compose_items(&ids[..count]).unwrap();
        assert_eq!(usize::from(packet[5]), count);
        assert_eq!(
            &packet[8..],
            ids[..count]
                .iter()
                .flat_map(|id| id.to_le_bytes())
                .collect::<Vec<_>>()
        );
    }
}
