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
            raw: vec![0; 75],
        })
        .unwrap();
    state
}
#[test]
fn trade_notifications_mirror_the_offer_but_never_settle_it_locally() {
    let mut a = client(A);
    let mut b = client(B);
    let notify = |s: &mut State, action, param| {
        s.apply_trade(
            TradePacket::decode(&TradePacket::encode(action, param)).unwrap(),
            None,
        )
    };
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
