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
fn mentor_and_remote_guild_values_are_scoped_to_the_session() {
    let mut s = State::default();
    s.initialize(test_hero()).unwrap();
    let mut p = [0u8; 72];
    p[0] = 72;
    p[2..4].copy_from_slice(&2066u16.to_le_bytes());
    p[4] = 6;
    p[20] = 52;
    p[24..28].copy_from_slice(&282u32.to_le_bytes());
    s.mentor_share(&p).unwrap();
    let snap = s.snapshot().unwrap();
    assert_eq!(snap.social.mentor_power, Some((282, 52)));
    assert!(snap.status_icons.iter().any(|c| c.id == 44));
    assert!(s.request_guild_name(37));
    assert!(!s.request_guild_name(37));
    s.guild_name(37, "Visitors".into());
    assert_eq!(s.snapshot().unwrap().social.guild_names[&37], "Visitors");
    p[20..28].fill(0);
    s.mentor_share(&p).unwrap();
    assert!(
        !s.snapshot()
            .unwrap()
            .status_icons
            .iter()
            .any(|c| c.id == 44)
    );
    s.initialize(test_hero()).unwrap();
    assert!(s.snapshot().unwrap().social.guild_names.is_empty());
    assert!(s.request_guild_name(37));
}

#[test]
fn trade_currency_replies_and_out_of_order_item_failures_are_scoped() {
    let mut state = State::default();
    state.initialize(test_hero()).unwrap();
    state.apply_trade(
        TradePacket {
            action: 3,
            param: 55,
        },
        Some("Buyer".into()),
    );
    let before = state.snapshot().unwrap().revision;
    state.sent_trade(6, 11);
    state.sent_trade(6, 22);
    assert_ne!(state.snapshot().unwrap().revision, before);
    for (action, param) in [(9, 500), (14, 100), (8, 750), (12, 200), (11, 11)] {
        state.apply_trade(TradePacket { action, param }, Some("Unrelated".into()));
    }
    let t = &state.trade;
    assert_eq!(t.partner_name, "Buyer");
    assert_eq!(t.own_items, [22]);
    assert_eq!((t.own_silver, t.own_emoney), (500, 100));
    assert_eq!((t.partner_silver, t.partner_emoney), (750, 200));
    assert!(!t.partner_accepted);
    state.apply_trade(
        TradePacket {
            action: 10,
            param: 0,
        },
        None,
    );
    assert!(state.trade.partner_accepted);
    for action in [4, 8, 12, 10] {
        state.apply_trade(TradePacket { action, param: 33 }, None);
    }
    assert_eq!(state.trade, Default::default());
}

#[test]
fn only_owned_pending_locks_enter_login_review() {
    let mut s = State::default();
    s.initialize(test_hero()).unwrap();
    let mut raw = [0u8; 44];
    raw[..4].copy_from_slice(&[44, 0, 240, 3]);
    raw[4] = 87;
    raw[8] = 22;
    raw[16] = 1;
    raw[38] = 3;
    let item = ItemInfo::decode(&raw).unwrap();
    let query = s.receive_owned_item(item.clone(), 0).unwrap().unwrap();
    assert_eq!(&query[..9], &[16, 0, 0, 8, 87, 0, 0, 0, 2]);
    assert!(s.receive_owned_item(item, 0).unwrap().is_none());
    let mut msg = query;
    msg[8] = 4;
    s.equip_lock_update(&msg).unwrap();
    assert!(s.snapshot().unwrap().unlocking.contains_key(&87));
    msg[8] = 3;
    s.equip_lock_update(&msg).unwrap();
    assert!(s.snapshot().unwrap().unlocking.is_empty());
    assert!(!s.snapshot().unwrap().items[0].locked());
    msg[8] = 0;
    msg[9] = 1;
    s.equip_lock_update(&msg).unwrap();
    assert!(s.snapshot().unwrap().items[0].locked());
    msg[8] = 1;
    msg[9] = 3;
    s.equip_lock_update(&msg).unwrap();
    assert!(s.snapshot().unwrap().items[0].unlocking());
    raw[38] = 1;
    s.item(ItemInfo::decode(&raw).unwrap()).unwrap();
    msg[8] = 2; // Delayed deadline reply after the lock was restored.
    s.equip_lock_update(&msg).unwrap();
    assert!(s.snapshot().unwrap().unlocking.is_empty());
}
#[test]
fn trial_minutes_status_and_list_completion_are_independent() {
    let mut s = State::default();
    s.initialize(test_hero()).unwrap();
    for (action, minutes) in [(5, 4320), (3, 0), (7, 123), (2, 0), (8, 0)] {
        let mut raw = TradeBuddyPacket::encode(77, action, "Alice").unwrap();
        raw[10..12].copy_from_slice(&u16::to_le_bytes(minutes));
        if action == 5 {
            raw[12..16].copy_from_slice(&321003u32.to_le_bytes());
        }
        s.apply_trade_buddy(TradeBuddyPacket::decode(&raw).unwrap());
    }
    let social = s.snapshot().unwrap().social;
    assert!(social.partners_loaded);
    let p = &social.partners[&77];
    assert_eq!(p.minutes_left, 123);
    assert_eq!(p.lookface, 321003);
    assert!(p.online);
    assert!(social.friends.is_empty());
}

#[test]
fn booth_acks_never_grant_items_or_reopen_another_shop() {
    let mut s = State::default();
    s.initialize(test_hero()).unwrap();
    let item = ItemInfo {
        identity: 101,
        kind: 120249,
        mode: 1,
        slot: 0,
        color: 3,
        raw: [0; 44],
    };
    s.item(item.clone()).unwrap();
    let ack = |kind, parameter| crate::items::Action {
        kind,
        parameter,
        identity: 101,
        timestamp: 0,
    };
    s.booth_action(crate::packet::Action {
        identity: 1001,
        data: 45,
        x: 100,
        y: 110,
        subtype: 111,
        facing: 6,
        timestamp: 0,
    });
    assert!(s.booth.own_booth);
    s.item_action(ack(29, 15)).unwrap();
    let listing = s.booth.items[0].clone();
    assert_eq!(listing.owner_id, 45);
    assert!(listing.is_emoney());
    s.item_action(ack(23, 45)).unwrap();
    assert!(s.booth.items.is_empty());
    s.set_booth(82, false, "Other".into());
    s.apply_booth_item(listing.clone());
    assert!(s.booth.items.is_empty());
    let mut current = listing.clone();
    current.owner_id = 82;
    s.apply_booth_item(current.clone());
    s.item_action(ack(23, 45)).unwrap();
    assert_eq!(s.booth.items, [current]);
    s.storage_clear();
    s.apply_booth_item(listing);
    assert!(!s.booth.open);
    assert_eq!(s.snapshot().unwrap().items, [item]);
    let req = crate::booth::encode_booth_action(21, 0, 82);
    assert_eq!(crate::items::Action::decode(&req).unwrap().parameter, 82);
}

#[test]
fn list_load_preserves_offline_flag_and_presence_deltas_preserve_names() {
    let mut state = State::default();
    state.initialize(test_hero()).unwrap();
    for (load, online, offline, delete, enemy) in [(15, 12, 13, 14, false), (19, 16, 17, 18, true)]
    {
        let mut p =
            FriendPacket::decode(&FriendPacket::encode(300, load, "Nadia").unwrap()).unwrap();
        p.lookface = 12;
        p.extra = 2;
        let entry = |s: &State| {
            let social = s.snapshot().unwrap().social;
            if enemy {
                social.enemies.get(&300).cloned()
            } else {
                social.friends.get(&300).cloned()
            }
        };
        state.apply_friend(p.clone());
        assert!(!entry(&state).unwrap().online);
        p.name.clear();
        p.lookface = 0;
        p.extra = 0;
        p.action = online;
        state.apply_friend(p.clone());
        let row = entry(&state).unwrap();
        assert!(row.online);
        assert_eq!(row.name, "Nadia");
        assert_eq!(row.rank, Some(12));
        p.action = offline;
        state.apply_friend(p.clone());
        assert!(!entry(&state).unwrap().online);
        p.action = delete;
        state.apply_friend(p);
        assert!(entry(&state).is_none());
    }
}
#[test]
fn message_board_body_stays_out_of_player_chat() {
    let mut state = State::default();
    state.initialize(test_hero()).unwrap();
    state
        .talk(Talk {
            sender_lookface: 0,
            channel: 2204,
            color: 0,
            sender: "Kira".into(),
            recipient: "Hero".into(),
            message: "Guild~news".into(),
            trailer: vec![],
        })
        .unwrap();
    let snap = state.snapshot().unwrap();
    assert!(snap.messages.is_empty());
    let body = snap.social.board_body.unwrap();
    assert_eq!(body.text, "Guild news");
    state.initialize(test_hero()).unwrap();
    assert!(state.snapshot().unwrap().social.board_body.is_none());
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
