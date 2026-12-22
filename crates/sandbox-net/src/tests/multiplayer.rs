//! Replay the two sides of the native notification sequences without a live account.
use crate::{
    packet::UserInfo,
    state::State,
    team::{TeamMemberPacket, TeamPacket},
    trade::TradePacket,
};
const A: u32 = 1_000_001;
const B: u32 = 1_000_002;
fn client(identity: u32) -> State {
    let mut state = State::default();
    let mut raw = vec![0; 75];
    raw[14..18].copy_from_slice(&100_u32.to_le_bytes());
    state
        .initialize(UserInfo {
            identity,
            name: identity.to_string(),
            mate: String::new(),
            lookface: 1003,
            level: 50,
            profession: 10,
            hair: 0,
            health: 500,
            raw,
        })
        .unwrap();
    state
}
fn notify(s: &mut State, action: u16, param: u32) {
    let packet = TradePacket::decode(&TradePacket::encode(action, param)).unwrap();
    s.apply_trade(packet, None);
}

fn sword(id: u32, mode: u8) -> crate::packet::ItemInfo {
    let mut raw = [0; 44];
    raw[..4].copy_from_slice(&[44, 0, 0xf0, 3]);
    raw[4..8].copy_from_slice(&id.to_le_bytes());
    raw[8..12].copy_from_slice(&410003u32.to_le_bytes());
    raw[16] = mode;
    raw[40] = 3;
    raw[43] = 91;
    crate::packet::ItemInfo::decode(&raw).unwrap()
}

#[test]
fn confirmed_trade_moves_the_exact_bag_item_once_and_preserves_server_cp() {
    let mut buyer = client(A);
    let mut seller = client(B);
    seller.item(sword(770960, 1)).unwrap();
    notify(&mut buyer, 3, B);
    notify(&mut seller, 3, A);
    seller.sent_trade(6, 770960);
    buyer.trade_partner_item(sword(770960, 2));
    buyer.sent_trade(13, 7);
    notify(&mut buyer, 14, 7);
    notify(&mut seller, 12, 7);
    for (s, id, cp) in [(&mut buyer, A, 43u64), (&mut seller, B, 57)] {
        s.sent_trade(10, 0);
        notify(s, 10, 0);
        let mut update = [0; 36];
        update[..4].copy_from_slice(&[36, 0, 0xf9, 3]);
        update[4..8].copy_from_slice(&id.to_le_bytes());
        update[8] = 1;
        update[12] = 30;
        update[16..24].copy_from_slice(&cp.to_le_bytes());
        s.receive(&update).unwrap();
        let before = s.snapshot().unwrap();
        assert_eq!(before.items.len(), usize::from(cp == 57));
        notify(s, 4, 0);
        let after = s.snapshot_since(Some(before.revision)).unwrap();
        assert!(!after.trade.open);
        assert_eq!(after.attributes[&30], cp);
        assert_eq!(after.items.len(), usize::from(cp == 43));
        notify(s, 4, 0);
        assert_eq!(s.snapshot().unwrap().items, after.items);
    }
    assert_eq!(buyer.snapshot().unwrap().items, [sword(770960, 1)]);
}

#[test]
fn trade_preview_cannot_replace_owned_data_or_settle_without_confirmation() {
    for (terminal, param, agreed) in [(5, 0, true), (4, 1, true), (4, 0, false), (4, 0, true)] {
        let mut s = client(A);
        s.item(sword(1, 1)).unwrap();
        notify(&mut s, 3, B);
        s.sent_trade(6, 1);
        notify(&mut s, 11, 1);
        s.trade_partner_item(sword(2, 2));
        s.item(sword(2, 3)).unwrap();
        let mut equipped = sword(3, 2);
        equipped.slot = 4;
        equipped.raw[18] = 4;
        s.trade_partner_item(equipped);
        s.trade_partner_item(sword(4, 2));
        s.sent_trade(10, 0);
        if agreed {
            notify(&mut s, 10, 0);
        }
        notify(&mut s, terminal, param);
        let mut expected = vec![sword(1, 1), sword(2, 3)];
        if terminal == 4 && param == 0 && agreed {
            expected.push(sword(4, 1));
        }
        assert_eq!(s.snapshot().unwrap().items, expected);
    }
}

#[test]
fn cancelled_trade_discards_both_offers_without_settlement() {
    let mut a = client(A);
    let mut b = client(B);
    notify(&mut a, 3, B);
    notify(&mut b, 3, A);
    let balances = (
        a.snapshot().unwrap().attributes,
        b.snapshot().unwrap().attributes,
    );
    a.sent_trade(7, 500);
    notify(&mut a, 9, 500);
    notify(&mut b, 8, 500);
    b.sent_trade(13, 100);
    notify(&mut b, 14, 100);
    notify(&mut a, 12, 100);
    assert_eq!((a.trade.partner_id, b.trade.partner_id), (B, A));
    assert_eq!((a.trade.own_silver, b.trade.partner_silver), (500, 500));
    assert_eq!((a.trade.partner_emoney, b.trade.own_emoney), (100, 100));
    a.sent_trade(10, 0);
    notify(&mut b, 10, 0);
    assert!(a.trade.own_accepted && b.trade.partner_accepted);
    assert!(!b.trade.own_accepted && !a.trade.partner_accepted);
    for s in [&mut a, &mut b] {
        notify(s, 5, 0);
        notify(s, 8, 999);
        assert_eq!(s.trade, Default::default());
    }
    assert_eq!(
        balances,
        (
            a.snapshot().unwrap().attributes,
            b.snapshot().unwrap().attributes
        )
    );
}

#[test]
fn successful_trade_updates_both_balances_once_on_server_completion() {
    let mut a = client(A);
    let mut b = client(B);
    notify(&mut a, 3, B);
    notify(&mut b, 3, A);
    a.sent_trade(7, 7);
    notify(&mut a, 9, 7);
    notify(&mut b, 8, 7);
    for (s, expected) in [(&mut a, 93), (&mut b, 107)] {
        s.sent_trade(10, 0);
        notify(s, 10, 0);
        let before = s.snapshot().unwrap();
        assert_eq!(before.attributes[&4], 100);
        notify(s, 4, 0);
        let after = s.snapshot_since(Some(before.revision)).unwrap();
        assert!(!after.trade.open);
        assert_eq!(after.attributes[&4], expected);
        notify(s, 4, 0);
        assert_eq!(s.snapshot().unwrap().attributes[&4], expected);
    }
}

#[test]
fn trade_ignores_unconfirmed_or_invalid_settlement() {
    let mut extended = TradePacket::encode(4, 0);
    extended.push(0);
    extended[0] = 13;
    assert!(TradePacket::decode(&extended).is_err());
    for (own, peer, ack, terminal) in [
        (7, 0, false, 4),
        (101, 0, true, 4),
        (0, u32::MAX, true, 4),
        (7, 2, true, 5),
        (7, 2, true, 16),
    ] {
        let mut s = client(A);
        notify(&mut s, 3, B);
        s.sent_trade(7, own);
        if ack {
            notify(&mut s, 9, own);
        }
        notify(&mut s, 8, peer);
        s.sent_trade(10, 0);
        notify(&mut s, 10, 0);
        notify(&mut s, terminal, 0);
        assert_eq!(s.snapshot().unwrap().attributes[&4], 100);
    }
}

#[test]
fn roster_is_consistent_on_both_clients_after_departure_and_dismissal() {
    let mut a = client(A);
    let mut b = client(B);
    let notify = |s: &mut State, action, id| {
        s.apply_team(
            TeamPacket::decode(&TeamPacket::encode(action, id)).unwrap(),
            None,
        )
    };
    notify(&mut a, 0, A);
    let add = |s: &mut State, id: u32| {
        let mut packet = [0u8; 144];
        packet[..6].copy_from_slice(&[144, 0, 2, 4, 0, 1]);
        packet[8..15].copy_from_slice(id.to_string().as_bytes());
        packet[24..28].copy_from_slice(&id.to_le_bytes());
        packet[28..32].copy_from_slice(&1003u32.to_le_bytes());
        packet[32..34].copy_from_slice(&500u16.to_le_bytes());
        packet[34..36].copy_from_slice(&400u16.to_le_bytes());
        s.apply_team_members(TeamMemberPacket::decode(&packet).unwrap());
    };
    for s in [&mut a, &mut b] {
        add(s, A);
        add(s, B);
        add(s, B);
        assert_eq!(s.snapshot().unwrap().team.leader_id, Some(A));
        assert_eq!(s.snapshot().unwrap().team.members.len(), 2);
    }
    assert_eq!(
        a.snapshot().unwrap().team.members,
        b.snapshot().unwrap().team.members
    );
    notify(&mut a, 2, B);
    notify(&mut b, 2, B);
    assert!(a.snapshot().unwrap().team.is_leader(A));
    assert_eq!(a.snapshot().unwrap().team.members.len(), 1);
    assert!(!b.snapshot().unwrap().team.in_team());
    for s in [&mut a, &mut b] {
        add(s, A);
        add(s, B);
        notify(s, 6, A);
        assert!(!s.snapshot().unwrap().team.in_team());
    }
}
