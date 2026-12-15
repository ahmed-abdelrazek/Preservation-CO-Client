use crate::{
    booth::BoothItem,
    creation::Talk,
    friends::{FriendInfo, FriendPacket, TradeBuddyPacket},
    guild::SyndicatePacket,
    packet::{ItemInfo, UserInfo},
    state::State,
    team::{TeamMemberPacket, TeamPacket},
    trade::TradePacket,
};

fn test_hero() -> UserInfo {
    UserInfo {
        identity: 1001,
        name: "Hero".into(),
        mate: String::new(),
        lookface: 1003,
        level: 50,
        profession: 10,
        hair: 10,
        health: 500,
        raw: vec![0; 75],
    }
}

#[test]
fn social_packets_roundtrip_and_reject_invalid_gbk() {
    let fp = FriendPacket::decode(&FriendPacket::encode(77, 15, "Alice").unwrap()).unwrap();
    assert_eq!(
        (fp.identity, fp.action, fp.name.as_str()),
        (77, 15, "Alice")
    );

    let mut fi_bytes = [0_u8; 40];
    fi_bytes[..2].copy_from_slice(&40_u16.to_le_bytes());
    fi_bytes[2..4].copy_from_slice(&2033_u16.to_le_bytes());
    fi_bytes[4..8].copy_from_slice(&77_u32.to_le_bytes());
    fi_bytes[12] = 130;
    fi_bytes[13] = 15;
    fi_bytes[16..20].copy_from_slice(&((100_u32 << 24) | 42).to_le_bytes());
    fi_bytes[20..23].copy_from_slice(b"Bob");
    let fi = FriendInfo::decode(&fi_bytes).unwrap();
    assert_eq!(
        (
            fi.identity,
            fi.level,
            fi.guild_id,
            fi.guild_rank,
            fi.mate.as_str()
        ),
        (77, 130, 42, 100, "Bob")
    );

    let tb = TradeBuddyPacket::decode(&TradeBuddyPacket::encode(88, 5, "Carol").unwrap()).unwrap();
    assert_eq!((tb.identity, tb.action, tb.name.as_str()), (88, 5, "Carol"));

    let tp = TeamPacket::decode(&TeamPacket::encode(4, 55)).unwrap();
    assert_eq!((tp.action, tp.player_id), (4, 55));

    let mut tm_bytes = vec![0_u8; 8 + 28];
    tm_bytes[..2].copy_from_slice(&36_u16.to_le_bytes());
    tm_bytes[2..4].copy_from_slice(&1026_u16.to_le_bytes());
    tm_bytes[4] = 0;
    tm_bytes[5] = 1;
    tm_bytes[8..12].copy_from_slice(b"Dave");
    tm_bytes[24..28].copy_from_slice(&55_u32.to_le_bytes());
    let tm = TeamMemberPacket::decode(&tm_bytes).unwrap();
    assert_eq!(tm.members.len(), 1);
    assert_eq!(
        (tm.members[0].identity, tm.members[0].name.as_str()),
        (55, "Dave")
    );

    let tr = TradePacket::decode(&TradePacket::encode(3, 99)).unwrap();
    assert_eq!((tr.action, tr.param), (3, 99));

    let syn =
        SyndicatePacket::decode(&SyndicatePacket::encode(6, 42, Some("Knights")).unwrap()).unwrap();
    assert_eq!(
        (syn.action, syn.param, syn.name.as_deref()),
        (6, 42, Some("Knights"))
    );

    let mut bi_bytes = [0_u8; 52];
    bi_bytes[..2].copy_from_slice(&52_u16.to_le_bytes());
    bi_bytes[2..4].copy_from_slice(&1108_u16.to_le_bytes());
    bi_bytes[4..8].copy_from_slice(&9001_u32.to_le_bytes());
    bi_bytes[8..12].copy_from_slice(&55_u32.to_le_bytes());
    bi_bytes[12..16].copy_from_slice(&2500_u32.to_le_bytes());
    bi_bytes[16..20].copy_from_slice(&120249_u32.to_le_bytes());
    bi_bytes[24] = 3;
    let bi = BoothItem::decode(&bi_bytes).unwrap();
    assert!(bi.is_emoney());
    assert_eq!((bi.item_id, bi.owner_id, bi.price), (9001, 55, 2500));

    // Outgoing Talk::encode preserves GBK and rejects non-GBK emoji.
    let talk = Talk {
        sender_lookface: 0,
        channel: 2001,
        color: 0x00ff_ffff,
        sender: "Hero".into(),
        recipient: "Alice".into(),
        message: "Hello!".into(),
        trailer: Vec::new(),
    };
    let encoded = talk.encode().unwrap();
    let decoded = Talk::decode(&encoded).unwrap();
    assert_eq!(
        (
            decoded.channel,
            decoded.recipient.as_str(),
            decoded.message.as_str()
        ),
        (2001, "Alice", "Hello!")
    );

    let non_gbk = Talk {
        message: "Hello 😀".into(),
        ..talk
    };
    assert!(non_gbk.encode().is_err());
}

#[test]
fn named_whisper_profile_round_trip() {
    let mut state = State::default();
    state.initialize(test_hero()).unwrap();
    let mut b = crate::friends::WhisperProfile::request("Visitor").unwrap();
    assert_eq!(&b[4..11], &[0, 0, 0, 0, 26, 1, 7]);
    assert_eq!(&b[11..], b"Visitor\0\0");
    let row = b"1234567 130 282 #NewGuild # Partner 12 1";
    b.truncate(b.len() - 2);
    b[9] = 2;
    b.push(row.len() as u8);
    b.extend_from_slice(row);
    b.extend_from_slice(&[0, 0]);
    let size = b.len() as u16;
    b[..2].copy_from_slice(&size.to_le_bytes());
    let msg = crate::combat::RoleEffect::decode(&b).unwrap();
    state.whisper_profile(&msg.names);
    state.whisper_profile(&["Visitor".into(), "invalid".into()]);
    let s = state.snapshot().unwrap();
    assert!(s.social.friends.is_empty());
    let p = &s.social.whisper_profiles["visitor"];
    assert_eq!(
        (p.identity, p.level, p.battle_power, p.rank),
        (1234567, 130, 282, 12)
    );
    assert_eq!((&*p.guild, &*p.spouse), ("NewGuild", "Partner"));
    assert!(crate::friends::WhisperProfile::request("0123456789012345").is_err());
}
#[test]
fn pigeon_rank_is_separate_from_delivery() {
    let mut state = State::default();
    state.initialize(test_hero()).unwrap();
    let mut ack = [15, 0, 2, 8, 3, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0];
    state.communication(&ack).unwrap();
    let queued = state.snapshot().unwrap();
    assert_eq!(queued.broadcast_rank, Some((queued.revision, 2)));
    assert!(queued.broadcasts.is_empty());
    ack[4] = 1;
    state.communication(&ack).unwrap();
    assert_eq!(
        state.snapshot().unwrap().broadcast_rank,
        queued.broadcast_rank
    );
    assert!(state.communication(&ack[..9]).is_err());
    state
        .talk(Talk {
            sender_lookface: 0,
            channel: 2500,
            color: 0,
            sender: "Visitor".into(),
            recipient: "ALLUSERS".into(),
            message: "Published".into(),
            trailer: vec![],
        })
        .unwrap();
    assert_eq!(state.snapshot().unwrap().broadcasts[0].text, "Published");
}

#[test]
fn trade_mode2_blacklist_and_whisper_unread_state_behave_cleanly() {
    let mut s = State::default();
    s.initialize(test_hero()).unwrap();

    // Blacklist filters incoming chat from that sender.
    s.add_blacklist("Spammer".into());
    s.talk(Talk {
        sender_lookface: 0,
        channel: 2001,
        color: 0,
        sender: "Spammer".into(),
        recipient: "Hero".into(),
        message: "Ignored".into(),
        trailer: Vec::new(),
    })
    .unwrap();
    assert!(s.snapshot().unwrap().whispers.is_empty());

    // Incoming whisper creates unread count and clears on mark_whisper_read.
    let mut incoming = Talk {
        sender_lookface: 0,
        channel: 2001,
        color: 0,
        sender: "Alice".into(),
        recipient: "Hero".into(),
        message: "Hi!".into(),
        trailer: vec![],
    }
    .encode()
    .unwrap();
    let face = 10_421_003_u32;
    incoming[20..24].copy_from_slice(&face.to_le_bytes());
    let decoded = Talk::decode(&incoming).unwrap();
    assert_eq!(decoded.sender_lookface, face);
    assert_eq!(&decoded.encode().unwrap()[20..24], &[0; 4]);
    s.talk(decoded).unwrap();
    let snapshot = s.snapshot().unwrap();
    assert_eq!(snapshot.messages.last().unwrap().sender_lookface, face);
    assert_eq!(snapshot.whispers[0].lookface, face);
    for _ in 0..101 {
        s.sent_chat(Talk {
            sender_lookface: 0,
            channel: 2001,
            color: 0,
            sender: "Hero".into(),
            recipient: "Alice".into(),
            message: "reply".into(),
            trailer: vec![],
        })
        .unwrap();
    }
    assert_eq!(s.snapshot().unwrap().whispers[0].lookface, face);
    assert_eq!(s.snapshot().unwrap().whispers[0].unread, 1);
    s.mark_whisper_read("Alice");
    assert_eq!(s.snapshot().unwrap().whispers[0].unread, 0);

    // 1008 mode 2 routes into trade.partner_items without touching inventory.
    s.apply_trade(
        TradePacket {
            action: 3,
            param: 77,
        },
        Some("Alice".into()),
    );
    let mut raw_item = [0_u8; 44];
    raw_item[..2].copy_from_slice(&44_u16.to_le_bytes());
    raw_item[2..4].copy_from_slice(&1008_u16.to_le_bytes());
    raw_item[4..8].copy_from_slice(&8888_u32.to_le_bytes());
    raw_item[8..12].copy_from_slice(&120249_u32.to_le_bytes());
    raw_item[16] = 2;
    let item = ItemInfo::decode(&raw_item).unwrap();
    s.trade_partner_item(item);
    let snap = s.snapshot().unwrap();
    assert!(snap.items.is_empty());
    assert_eq!(snap.trade.partner_items.len(), 1);
    assert_eq!(snap.trade.partner_items[0].identity, 8888);

    // Map transfer clears trade, booth, and pending prompt.
    s.storage_clear();
    assert!(!s.snapshot().unwrap().trade.open);
}
