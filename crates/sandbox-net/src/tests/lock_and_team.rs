use super::*;

#[test]
fn lock_requests_use_confirmed_item_and_wait_for_reply() {
    let s = fixture_session([300, 400]);
    let mut item = packet::ItemInfo {
        identity: 1234,
        kind: 480339,
        mode: 1,
        slot: 0,
        color: 3,
        raw: [0; 44],
    };
    for (flags, action) in [(0, 0), (1, 1), (3, 0)] {
        let previous = item.clone();
        item.raw[38] = flags;
        s.state.lock().unwrap().item(item.clone()).unwrap();
        if previous != item {
            assert!(s.change_item_lock(&previous).is_err());
        }
        s.change_item_lock(&item).unwrap();
        let bytes = s.commands.lock().unwrap().pop_front().unwrap().bytes;
        assert_eq!(bytes.len(), 16);
        assert_eq!(packet::word(&bytes, 2).unwrap(), 2048);
        assert_eq!(packet::dword(&bytes, 4).unwrap(), 1234);
        assert_eq!(bytes[8], action);
        assert!(s.status(None).unwrap().items.contains(&item));
    }
}
#[test]
fn improve_checks_material_service_and_range_before_spending() {
    let s = fixture_session([300, 400]);
    for (identity, kind) in [(101, 410003), (102, 1088001), (103, 1088000)] {
        s.state
            .lock()
            .unwrap()
            .item(packet::ItemInfo {
                identity,
                kind,
                slot: 0,
                mode: 1,
                color: 0,
                raw: [0; 44],
            })
            .unwrap();
    }
    let mut npc = packet::NpcInfo::fixture(10019, 320, 380, 150, 7);
    for (kind, x) in [(7, 320), (6, 321), (6, 320)] {
        npc.kind = kind;
        npc.x = x;
        s.entities.lock().unwrap().upsert(npc.clone()).unwrap();
        if kind == 7 || x == 321 {
            assert!(s.improve_item(101, 102, true).is_err());
        }
    }
    assert!(s.improve_item(101, 102, false).is_err());
    assert!(s.improve_item(101, 103, true).is_err());
    assert!(s.commands.lock().unwrap().is_empty());
    s.improve_item(101, 102, true).unwrap();
    s.improve_item(101, 103, false).unwrap();
    let q = s.commands.lock().unwrap();
    assert_eq!(crate::items::Action::decode(&q[0].bytes).unwrap().kind, 20);
    assert_eq!(crate::items::Action::decode(&q[1].bytes).unwrap().kind, 19);
}
#[test]
fn warehouse_open_reserves_the_balance_query_before_setting_pending_state() {
    let s = fixture_session([300, 400]);
    let npc = packet::NpcInfo::fixture(44, 300, 400, 350, 3);
    s.entities.lock().unwrap().upsert(npc).unwrap();
    s.commands
        .lock()
        .unwrap()
        .extend((0..15).map(|_| vec![0; 12].into()));
    assert!(s.warehouse_request(44, 0, 0, None).is_err());
    assert!(s.status(None).unwrap().warehouse.is_none());
    assert_eq!(s.commands.lock().unwrap().len(), 15);
    s.commands.lock().unwrap().clear();
    s.warehouse_request(44, 0, 0, None).unwrap();
    let q = s.commands.lock().unwrap();
    assert_eq!(q.len(), 2);
    assert_eq!(crate::items::Action::decode(&q[1].bytes).unwrap().kind, 9);
}
#[test]
fn extended_shop_flag_uses_the_packed_name_and_checks_occupancy() {
    let s = fixture_session([300, 400]);
    let mut b = [0u8; 37];
    b[..5].copy_from_slice(&[37, 0, 85, 4, 99]);
    b[16..24].copy_from_slice(&[42, 1, 144, 1, 62, 4, 16, 0]);
    b[26..].copy_from_slice(b"\x01\x08ShopFlag\x00");
    let mut flag = packet::NpcInfo::decode(&b).unwrap();
    assert_eq!(flag.name.as_deref(), Some("ShopFlag"));
    s.entities.lock().unwrap().upsert(flag.clone()).unwrap();
    assert!(s.booth_query(99, "ShopFlag".into()).is_err());
    assert_eq!(s.booth_target(99).unwrap(), [300, 400]);
    flag.identity = 100;
    flag.x = 301;
    flag.kind = 1;
    s.entities.lock().unwrap().upsert(flag).unwrap();
    assert!(s.booth_open(99).is_err());
    assert!(s.commands.lock().unwrap().is_empty());
}
#[test]
fn silver_drop_validates_amount_and_local_tile() {
    use crate::items::{Action, drop_position, silver_drop};
    let pos = drop_position(301, 399);
    let send = |n| silver_drop(n, 500, pos, [300, 400]);
    assert!(send(99).is_err());
    assert!(send(501).is_err());
    assert!(silver_drop(100, 500, pos, [303, 399]).is_err());
    let b = Action::decode(&send(100).unwrap()).unwrap();
    assert_eq!((b.identity, b.parameter, b.kind), (100, pos, 12));
}
#[test]
fn furniture_visibility_and_deletion() {
    let s = fixture_session([300, 400]);
    for shift in [0, 8] {
        let mut b = vec![0; 26 + shift];
        b[0] = b.len() as u8;
        let kind = if shift == 0 { 2030u16 } else { 1109 };
        b[2..4].copy_from_slice(&kind.to_le_bytes());
        b[4] = 99;
        b[8 + shift..18 + shift].copy_from_slice(&[45, 1, 144, 1, 51, 0, 25, 0, 32, 0]);
        b[18 + shift..].copy_from_slice(b"\x01\x05Table\x00");
        let p = packet::NpcInfo::decode(&b).unwrap();
        assert_eq!(
            (p.lookface, p.kind, p.name.as_deref()),
            (51, 25, Some("Table"))
        );
        s.entities.lock().unwrap().upsert(p).unwrap();
    }
    let m = s.movement().unwrap();
    let offer = crate::dialog::Placement {
        lookface: 51,
        kind: 25,
        origin: m.destination(),
        sent: m.sent,
        epoch: m.epoch,
    };
    s.dialog.lock().unwrap().placement = Some(offer);
    assert!(!s.furniture_space([301, 400]));
    assert!(s.furniture_space([302, 400]));
    assert!(!s.furniture_space([319, 400]));
    assert!(s.place_furniture(offer, [301, 400]).is_err());
    assert_eq!(s.placement(), Some(offer));
    assert!(s.cancel_placement());
    s.remove_furniture(99).unwrap();
    let b = s.commands.lock().unwrap().pop_front().unwrap().bytes;
    assert_eq!(b, [16, 0, 239, 7, 99, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0]);
}
#[test]
fn furniture_requires_current_server_offer() {
    let s = fixture_session([300, 400]);
    let m = s.movement().unwrap();
    let offer = crate::dialog::Placement {
        lookface: 51,
        kind: 25,
        origin: m.destination(),
        sent: m.sent,
        epoch: m.epoch,
    };
    assert!(s.place_furniture(offer, [301, 400]).is_err());
    s.dialog.lock().unwrap().placement = Some(offer);
    assert!(s.place_furniture(offer, [320, 400]).is_err());
    assert!(s.cancel_placement());
    assert!(s.commands.lock().unwrap().is_empty());
    s.dialog.lock().unwrap().placement = Some(offer);
    s.place_furniture(offer, [301, 400]).unwrap();
    assert!(s.placement().is_none());
    let b = s.commands.lock().unwrap().pop_front().unwrap().bytes;
    assert_eq!(
        b,
        [
            20, 0, 238, 7, 0, 0, 0, 0, 45, 1, 144, 1, 51, 0, 0, 0, 0, 0, 0, 0
        ]
    );
}
#[test]
fn deletion_is_bound_to_the_current_character() {
    let s = fixture_session([300, 400]);
    assert!(s.delete_character(77, 0).is_err());
    s.delete_character(42, 1234).unwrap();
    let b = packet::Action::decode(&s.commands.lock().unwrap().pop_front().unwrap().bytes).unwrap();
    assert_eq!(
        (b.identity, b.subtype, b.x, b.y, b.data),
        (42, 95, 300, 400, 1234)
    );
}
#[test]
fn guild_relations_resolve_in_either_wire_order_and_remove_by_id() {
    use crate::guild::{Guild, SyndicatePacket};
    let session = fixture_session([300, 400]);
    let mut state = session.state.lock().unwrap();
    let mut status = [0; 40];
    status[..5].copy_from_slice(&[40, 0, 82, 4, 1]);
    let relation = |action, id| {
        let bytes = SyndicatePacket::encode(action, id, None).unwrap();
        assert_eq!(bytes.len(), 12);
        SyndicatePacket::decode(&bytes).unwrap()
    };
    // The name can precede our own guild status on admission.
    state.guild_string(21, 902, "LabBeta".into());
    state.guild(Guild::decode(&status).unwrap());
    state.apply_syndicate(relation(7, 902));
    assert!(!state.request_relation_name(902));
    assert_eq!(state.snapshot().unwrap().guild.unwrap().allies, ["LabBeta"]);
    state.apply_syndicate(relation(9, 75));
    assert!(state.request_relation_name(75));
    assert!(!state.request_relation_name(75));
    state.guild_string(3, 75, "Rival".into());
    state.guild_string(22, 75, "Rival".into());
    state.guild(Guild::decode(&status).unwrap());
    assert_eq!(state.snapshot().unwrap().guild.unwrap().enemies, ["Rival"]);
    state.apply_syndicate(relation(8, 902));
    state.apply_syndicate(relation(10, 75));
    state.guild_string(3, 75, "Rival".into());
    let g = state.snapshot().unwrap().guild.unwrap();
    assert!(g.allies.is_empty() && g.enemies.is_empty());
    state.apply_syndicate(relation(7, 75));
    status[4] = 2;
    state.guild(Guild::decode(&status).unwrap());
    assert!(state.snapshot().unwrap().guild.unwrap().allies.is_empty());
}
#[test]
fn guild_roster_and_permission_checks() {
    use crate::guild::*;
    let s = fixture_session([300, 400]);
    assert!(s.guild_members(u32::MAX).is_err());
    assert!(s.guild_action(1, 0, None).is_err());
    let mut g = [0; 40];
    g[..5].copy_from_slice(&[40, 0, 82, 4, 7]);
    g[20] = 50;
    s.state.lock().unwrap().guild(Guild::decode(&g).unwrap());
    assert!(s.guild_action(3, 0, None).is_err());
    assert!(s.guild_action(2, 77, None).is_err());
    assert!(s.send_chat(2111, "大家", "Notice").is_err());
    s.guild_members(u32::MAX).unwrap();
    assert_eq!(
        s.commands.lock().unwrap().pop_front().unwrap().bytes,
        [12, 0, 247, 3, 255, 255, 255, 255, 11, 0, 0, 0]
    );
    let mut page = member_request(17);
    page[9] = 1;
    page.splice(10..10, b"\x0bGuest 120 1".iter().copied());
    page[0] = page.len() as u8;
    let (cursor, rows) = member_page(&page).unwrap();
    assert_eq!(cursor, 17);
    assert_eq!(rows[0].name, "Guest");
    assert!(rows[0].online);
    let mut state = s.state.lock().unwrap();
    state.guild_page(cursor, rows);
    state.guild_string(21, 55, "Ally".into());
    state.guild_string(22, 56, "Enemy".into());
    g[12] = 100;
    state.guild(Guild::decode(&g).unwrap());
    let status = state.snapshot().unwrap().guild.unwrap();
    assert_eq!(status.members.len(), 1);
    assert_eq!(status.allies, ["Ally"]);
    assert_eq!(status.enemies, ["Enemy"]);
    g[20] = 100;
    state.guild(Guild::decode(&g).unwrap());
    drop(state);
    s.send_chat(2111, "大家", "Notice").unwrap();
    let post = s.commands.lock().unwrap().pop_front().unwrap().bytes;
    let talk = crate::creation::Talk::decode(&post).unwrap();
    assert_eq!(talk.channel, 2111);
    assert_eq!(talk.recipient, "大家");
    assert_eq!(talk.message, "Notice");
    assert!(s.guild_action(4, 0, Some("Guest")).is_err());
    {
        let mut state = s.state.lock().unwrap();
        state.guild_name(7, "NewGuild".into());
        state.whisper_profile(&[
            "Guest".into(),
            "1234567 120 230 #NewGuild # Partner 12 1".into(),
        ]);
    }
    g[12..16].copy_from_slice(&99_999u32.to_le_bytes());
    s.state.lock().unwrap().guild(Guild::decode(&g).unwrap());
    assert!(s.guild_action(4, 0, Some("Guest")).is_err());
    g[12..16].copy_from_slice(&100_000u32.to_le_bytes());
    s.state.lock().unwrap().guild(Guild::decode(&g).unwrap());
    s.guild_action(4, 0, Some("Guest")).unwrap();
    let kick = s.commands.lock().unwrap().pop_front().unwrap().bytes;
    assert_eq!(packet::word(&kick, 4).unwrap(), 4);
    assert_eq!(packet::dword(&kick, 8).unwrap(), 1234567);
    page[10] = 100;
    assert!(member_page(&page).is_err());
}
#[test]
fn guide_invitation_requires_a_matching_reply_and_server_roster() {
    use crate::state::mentor::Request;
    let s = fixture_session([300, 400]);
    let mut offer = [0; 26];
    offer[..5].copy_from_slice(&[26, 0, 17, 8, 8]);
    offer[8] = 77;
    offer[12] = 42;
    offer[20..23].copy_from_slice(&[1, 1, b'M']);
    s.state.lock().unwrap().guide_packet(&offer).unwrap();
    assert!(s.guide(Request::Reply(88, 8, true)).is_err());
    s.guide(Request::Reply(77, 8, true)).unwrap();
    let reply = s.commands.lock().unwrap().pop_front().unwrap().bytes;
    assert_eq!(reply.len(), 24);
    assert_eq!((reply[4], reply[8], reply[12], reply[16]), (8, 77, 42, 1));
    assert!(s.guide(Request::Reply(77, 8, true)).is_err());
    assert!(s.status(None).unwrap().social.mentors.is_empty());
    let mut row = [0; 78];
    row[..5].copy_from_slice(&[78, 0, 18, 8, 2]);
    row[8] = 42;
    row[12] = 77;
    row[48] = 1;
    row[68..75].copy_from_slice(&[3, 1, b'M', 1, b'A', 1, b'S']);
    let mut state = s.state.lock().unwrap();
    state.guide_packet(&row).unwrap();
    state.guide_packet(&row).unwrap();
    let roster = state.snapshot().unwrap().social.mentors;
    assert_eq!(roster.len(), 1);
    let member = &roster[0];
    assert!(member.online && !member.is_mentor);
    assert_eq!((&*member.name, &*member.spouse), ("A", "S"));
    offer[4] = 16;
    state.guide_packet(&offer).unwrap();
    assert!(state.snapshot().unwrap().social.mentors.is_empty());
}

#[test]
fn guide_stones_require_one_hundred_units_and_a_fresh_balance() {
    use crate::state::mentor::Request;
    let s = fixture_session([300, 400]);
    let mut msg = [0; 40];
    msg[..5].copy_from_slice(&[40, 0, 19, 8, 4]);
    msg[24] = 50;
    msg[32] = 2;
    msg[34] = 99;
    s.state.lock().unwrap().guide_packet(&msg).unwrap();
    assert_eq!(
        s.status(None).unwrap().social.guide.rewards,
        Some([50, 2, 99])
    );
    assert!(s.guide(Request::Claim(2)).is_err());
    msg[34] = 100;
    s.state.lock().unwrap().guide_packet(&msg).unwrap();
    s.commands
        .lock()
        .unwrap()
        .extend((0..15).map(|_| vec![0].into()));
    assert!(s.guide(Request::Claim(2)).is_err());
    assert_eq!(s.commands.lock().unwrap().len(), 15);
    s.commands.lock().unwrap().clear();
    s.guide(Request::Claim(2)).unwrap();
    assert!(s.guide(Request::Claim(2)).is_err());
    let mut q = s.commands.lock().unwrap();
    assert_eq!(q.pop_front().unwrap().bytes[4], 3);
    assert_eq!(q.pop_front().unwrap().bytes[4], 4);
}

#[test]
fn team_auto_modes_respect_role_capacity_and_cooldown() {
    let s = fixture_session([300, 400]);
    assert!(s.set_team_auto(true, true).is_err());
    s.set_team_auto(false, true).unwrap();
    let now = std::time::Instant::now();
    let mut state = s.state.lock().unwrap();
    let scan = state.team_scan_due(now).unwrap();
    let candidates = [(1, 1, 5), (2, 1, 2), (3, 3, 1), (4, 0, 0)];
    assert_eq!(
        state.auto_requests(now, scan, candidates.into_iter()),
        vec![crate::team::TeamPacket::encode(1, 3)]
    );
    assert!(state.team_scan_due(now).is_none());
    let later = now + std::time::Duration::from_secs(30);
    let scan = state.team_scan_due(later).unwrap();
    assert!(
        state
            .auto_requests(later, scan, candidates.into_iter())
            .is_empty()
    );
    state.apply_team(
        crate::team::TeamPacket {
            action: 0,
            player_id: 0,
        },
        None,
    );
    drop(state);
    assert!(s.set_team_auto(false, true).is_err());
    s.set_team_auto(true, true).unwrap();
    let mut state = s.state.lock().unwrap();
    let later = now + std::time::Duration::from_secs(60);
    let scan = state.team_scan_due(later).unwrap();
    assert_eq!(
        state.auto_requests(later, scan, candidates.into_iter()),
        vec![crate::team::TeamPacket::encode(4, 4)]
    );
    assert_eq!(
        s.commands.lock().unwrap().back().map(|c| &c.bytes),
        Some(&crate::team::auto_invite_packet(true))
    );
}

#[test]
fn recruitment_uses_visibility_order_and_defers_overflow() {
    use std::time::{Duration, Instant};
    for invite in [false, true] {
        let s = fixture_session([200, 200]);
        let mut state = s.state.lock().unwrap();
        let mut entities = s.entities.lock().unwrap();
        if invite {
            state.apply_team(
                crate::team::TeamPacket {
                    action: 0,
                    player_id: 0,
                },
                None,
            );
        }
        state.set_team_auto(invite, true);
        for id in [
            1_000_006, 1_000_003, 1_000_001, 1_000_005, 1_000_002, 1_000_004,
        ] {
            let bytes = crate::actors::tests::spawn_packet(id);
            entities
                .spawn(crate::actors::Spawn::decode(&bytes).unwrap())
                .unwrap();
            if id == 1_000_002 {
                entities.actor_team(id, id, 5);
            } else if !invite {
                entities.actor_team(id, id, 1);
            }
        }
        let start = Instant::now();
        let mut scan = |now| {
            let due = state.team_scan_due(now).unwrap();
            state.auto_requests(now, due, entities.team_candidates())
        };
        let request = |id| crate::team::TeamPacket::encode(if invite { 4 } else { 1 }, id);
        assert_eq!(
            scan(start),
            [1_000_006, 1_000_003, 1_000_001, 1_000_005].map(request)
        );
        assert_eq!(scan(start + Duration::from_secs(30)), [request(1_000_004)]);
    }
}

#[test]
fn recruitment_rescans_at_thirty_seconds_and_retries_each_target_at_sixty() {
    use std::time::{Duration, Instant};
    for invite in [false, true] {
        let s = fixture_session([300, 400]);
        let mut state = s.state.lock().unwrap();
        if invite {
            state.apply_team(
                crate::team::TeamPacket {
                    action: 0,
                    player_id: 0,
                },
                None,
            );
        }
        state.set_team_auto(invite, true);
        let candidate = |id| if invite { (id, 0, 0) } else { (id, id, 1) };
        let request = |id| crate::team::TeamPacket::encode(if invite { 4 } else { 1 }, id);
        let start = Instant::now();
        let first = state.team_scan_due(start).unwrap();
        assert_eq!(
            state.auto_requests(start, first, std::iter::once(candidate(51))),
            [request(51)]
        );
        for (seconds, eligible) in [(30, 52), (60, 51), (90, 52)] {
            let now = start + Duration::from_secs(seconds);
            assert!(
                state
                    .team_scan_due(now - Duration::from_millis(1))
                    .is_none()
            );
            let scan = state.team_scan_due(now).unwrap();
            assert_eq!(
                state.auto_requests(now, scan, [51, 52].into_iter().map(candidate)),
                [request(eligible)]
            );
        }
    }
}

#[test]
fn team_requests_wait_for_membership_and_recheck_prompts() {
    use crate::team::{TeamMember, TeamMemberPacket, TeamPacket};
    let s = fixture_session([300, 400]);
    let receive = |action, player_id| {
        s.state
            .lock()
            .unwrap()
            .apply_team(TeamPacket { action, player_id }, None)
    };
    assert!(s.team_action(4, 12).is_err());
    s.team_action(0, 0).unwrap();
    assert!(!s.status(None).unwrap().team.in_team());
    receive(0, 0);
    let captain = s.status(None).unwrap().team;
    assert!(captain.is_leader(42));
    assert!(captain.close_item && !captain.close_money && !captain.forbid_join);
    assert_eq!(captain.members[0].identity, 42);
    assert!(s.team_action(2, 0).is_err());
    receive(1, 12);
    assert!(s.team_action(5, 13).is_err());
    s.team_action(5, 12).unwrap();
    assert!(s.team_action(5, 12).is_err());
    s.team_action(10, 0).unwrap();
    assert!(s.status(None).unwrap().team.close_money);
    receive(6, 42);
    receive(4, 12);
    s.team_action(3, 12).unwrap();
    assert!(s.status(None).unwrap().pending_prompt.is_none());
    s.state
        .lock()
        .unwrap()
        .apply_team_members(TeamMemberPacket {
            action: 0,
            members: [12, 42]
                .map(|identity| TeamMember {
                    identity,
                    name: identity.to_string(),
                    lookface: 1003,
                    max_hp: 500,
                    hp: 400,
                })
                .to_vec(),
        });
    assert!(s.query_teammate(42).is_err());
    assert!(s.query_teammate(13).is_err());
    s.query_teammate(12).unwrap();
    let mut action =
        packet::Action::decode(&s.commands.lock().unwrap().back().unwrap().bytes).unwrap();
    assert_eq!(
        (action.subtype, action.identity, action.data),
        (106, 12, 12)
    );
    action.x = 150;
    action.y = 300;
    {
        let mut state = s.state.lock().unwrap();
        state.team_location(1015, action);
        action.subtype = 101;
        action.data = 1016;
        state.team_location(1015, action);
        let team = state.snapshot().unwrap().team;
        assert!(team.captain_location.is_none());
        assert_eq!(team.member_location.unwrap().tile, [150, 300]);
        action.data = 1015;
        state.team_location(1015, action);
        assert_eq!(
            state
                .snapshot()
                .unwrap()
                .team
                .captain_location
                .unwrap()
                .identity,
            12
        );
        action.data = 1002;
        state.team_location(1015, action);
        assert!(state.snapshot().unwrap().team.captain_location.is_none());
        state.clear_team_locations();
        assert!(state.snapshot().unwrap().team.member_location.is_none());
    }
    let mut hp = [0; 36];
    hp[..2].copy_from_slice(&36u16.to_le_bytes());
    hp[2..4].copy_from_slice(&1017u16.to_le_bytes());
    hp[4..8].copy_from_slice(&12u32.to_le_bytes());
    hp[8] = 1;
    hp[16] = 90;
    s.state.lock().unwrap().receive(&hp).unwrap();
    let snapshot = s.status(None).unwrap();
    assert_eq!(snapshot.team.members[0].hp, 90);
    let mut left = snapshot.team.clone();
    left.apply_team_packet(
        &TeamPacket {
            action: 2,
            player_id: 12,
        },
        42,
    );
    assert!(!left.in_team());
    assert_eq!(snapshot.character.health, 100);
    assert!(s.team_action(6, 0).is_err());
    assert!(s.team_action(10, 0).is_err());
    s.team_action(2, 0).unwrap();
    receive(7, 42);
    assert_eq!(s.status(None).unwrap().team, Default::default());
}
#[test]
fn stale_partner_and_crafting_actions_never_queue() {
    let s = fixture_session([300, 400]);
    for a in [1, 4, 5, 7] {
        assert!(s.trade_buddy_action(77, a, "Old").is_err())
    }
    assert!(s.improve_item(77, 77, false).is_err());
    assert!(s.compose_items(&[77, 88, 99]).is_err());
    assert!(s.enchant_item(77, 88).is_err());
    assert!(s.fuse_items(1, &[77]).is_err());
    assert!(s.commands.lock().unwrap().is_empty());
}
#[test]
fn confirmed_death_clears_only_the_victims_team_hp_until_updated() {
    let s = fixture_session([300, 400]);
    let mut state = s.state.lock().unwrap();
    let captain = 1_000_001u32;
    state.apply_team_members(crate::team::TeamMemberPacket {
        action: 0,
        members: vec![crate::team::TeamMember {
            name: "Captain".into(),
            identity: captain,
            lookface: 1003,
            hp: 3,
            max_hp: 93,
        }],
    });
    let attack = crate::combat::attack(415145, captain, [74, 76]).unwrap();
    let mut hit = crate::combat::Interaction::decode(&attack).unwrap();
    state.combat(&hit);
    assert_eq!(state.snapshot().unwrap().team.members[0].hp, 3);
    hit.kind = 14;
    hit.target = captain + 1;
    state.combat(&hit);
    assert_eq!(state.snapshot().unwrap().team.members[0].hp, 3);
    hit.target = captain;
    let revision = state.snapshot().unwrap().revision;
    state.combat(&hit);
    assert_ne!(state.snapshot().unwrap().revision, revision);
    assert_eq!(state.snapshot().unwrap().team.members[0].hp, 0);
    assert_eq!(state.snapshot().unwrap().team.members[0].max_hp, 93);
    assert_eq!(state.snapshot().unwrap().character.health, 100);

    let mut hp = [0; 36];
    hp[..2].copy_from_slice(&36u16.to_le_bytes());
    hp[2..4].copy_from_slice(&1017u16.to_le_bytes());
    hp[4..8].copy_from_slice(&captain.to_le_bytes());
    hp[8] = 1;
    hp[16] = 93;
    state.receive(&hp).unwrap();
    assert_eq!(state.snapshot().unwrap().team.members[0].hp, 93);
}
