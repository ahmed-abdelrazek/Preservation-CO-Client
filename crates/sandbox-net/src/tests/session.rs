impl super::Entry {
    fn changes_map(&self, action: super::packet::Action) -> bool {
        if self.expected != 130
            || !(action.subtype == 74 || action.subtype == 86 && action.identity == self.identity)
        {
            return false;
        }
        self.location
            .is_some_and(|location| location.map != action.data)
    }
}
#[test]
fn game_redirects_reject_addresses_that_cannot_be_one_server() {
    use super::redirect_address;
    for bad in ["0.0.0.0", "255.255.255.255", "224.0.0.1", "::", "ff02::1"] {
        assert!(redirect_address(bad.parse().unwrap()).is_err(), "{bad}");
    }
    for good in ["127.0.0.1", "192.168.1.20", "203.0.113.9", "2001:db8::1"] {
        assert_eq!(
            redirect_address(good.parse().unwrap()).unwrap().port(),
            5816
        );
    }
}
#[test]
fn wiped_secret_derefs_as_a_slice() {
    let wiped = super::Wiped(vec![7; 8]);
    let alias: &[u8] = &wiped;
    assert_eq!(alias, &[7; 8]);
}
#[test]
fn terminal_failure_is_delivered_after_a_full_queue_drains() {
    use super::{Event, Phase, deliver_final};
    use std::{sync::mpsc, thread, time::Duration};
    let (sender, receiver) = mpsc::sync_channel(1);
    sender
        .try_send(Event::Phase(Phase::ConnectingAccount))
        .unwrap();
    let reader = thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        let first = receiver.recv().unwrap();
        (first, receiver.recv().unwrap())
    });
    deliver_final(&sender, Event::Failed("lost".into()));
    let (first, second) = reader.join().unwrap();
    assert!(matches!(first, Event::Phase(_)));
    assert!(matches!(second, Event::Failed(message) if message == "lost"));
}
#[test]
fn cancelling_an_attack_discards_unsent_melee_and_bow_but_keeps_other_commands() {
    let now = std::time::Instant::now();
    let repeat = std::sync::Mutex::new(Some(crate::combat::Repeat {
        target: 400001,
        map: 1002,
        epoch: 7,
        reach: 1,
        interval: std::time::Duration::from_millis(500),
        last_sent: now,
        next: now,
    }));
    let magic = crate::combat::cast(1000001, 0, [20, 30], 1115, 0).unwrap();
    let commands = std::sync::Mutex::new(std::collections::VecDeque::from(
        [
            crate::combat::attack(1000001, 400001, [20, 30]).unwrap(),
            magic.clone(),
            crate::combat::shoot(1000001, 400001, [20, 30]).unwrap(),
        ]
        .map(QueuedCommand::from),
    ));
    super::cancel_attacks(&repeat, &commands);
    assert!(repeat.lock().unwrap().is_none());
    assert_eq!(
        commands
            .lock()
            .unwrap()
            .iter()
            .map(|c| &c.bytes)
            .collect::<Vec<_>>(),
        vec![&magic]
    );
}
use super::*;
#[path = "lock_and_team.rs"]
mod lock_and_team;
#[test]
fn entry_requires_ordered_acknowledgements_and_retains_the_server_location() {
    let mut state = Entry::new(42).unwrap();
    let clock = Instant::now();
    let mut reply = state.request(clock);
    reply.subtype = 75;
    assert!(!state.accept(reply).unwrap());
    reply.subtype = 74;
    reply.identity = 0; // Native receiver substitutes the local identity.
    reply.data = 1015;
    reply.x = 286;
    reply.y = 90;
    reply.facing = 7;
    assert!(state.accept(reply).unwrap());
    assert!(!state.accept(reply).unwrap()); // duplicate map reply
    for subtype in [75, 76, 77, 78, 97] {
        let mut reply = state.request(clock);
        assert_eq!(reply.subtype, subtype);
        reply.identity = 99;
        assert!(!state.accept(reply).unwrap());
        reply.identity = 42;
        let bytes = reply.encode();
        for end in 0..bytes.len() {
            assert!(packet::Action::decode(&bytes[..end]).is_err());
        }
        assert!(
            state
                .accept(packet::Action::decode(&bytes).unwrap())
                .unwrap()
        );
    }
    assert_eq!(state.expected, 130);
    let mut teleport = state.request(clock);
    teleport.subtype = 86;
    teleport.data = 1015;
    teleport.x = 286;
    teleport.y = 90;
    assert!(!state.changes_map(teleport));
    teleport.data = 1002;
    assert!(state.changes_map(teleport));
    teleport.identity = 99;
    assert!(!state.changes_map(teleport));
    teleport.subtype = 74;
    assert!(state.changes_map(teleport));
    assert_eq!(
        state.location,
        Some(packet::WorldLocation {
            map: 1015,
            x: 286,
            y: 90,
            facing: 7
        })
    );
    assert!(!state.accept(state.request(clock)).unwrap());
    assert!(Entry::new(0).is_err());
    let mut state = Entry::new(42).unwrap();
    assert!(state.accept(state.request(clock)).is_err()); // map zero
}
#[test]
fn silent_admission_can_refresh_once_without_reusing_the_redirect() {
    let target = "127.0.0.1:9958".parse().unwrap();
    let initial = Login::new(target, None, "Fixture", "user", "password").unwrap();
    let credentials = initial.creation.as_ref().unwrap();
    assert!(initial.retry_allowed());
    let retry = initial.fresh_admission(credentials, false);
    assert!(!retry.retry_allowed());
    assert_eq!(retry.packet, initial.packet);
    assert_eq!(retry.creation.as_ref().unwrap().identity, 0);
    assert!(!initial.fresh_admission(credentials, true).retry_allowed());
}

#[test]
fn client_accepts_loopback_lan_and_other_ip_endpoints_without_a_self_ip_filter() {
    // Validation only; this test never connects to these addresses.
    for address in [
        "127.0.0.1:9958",
        "192.168.1.5:9958",
        "203.0.113.7:9958",
        "[::1]:9958",
    ] {
        let address: SocketAddr = address.parse().unwrap();
        let request = Login::new(address, Some(address), "Fixture", "user", "password").unwrap();
        assert_eq!(request.target, address.into());
        assert_eq!(request.game_override, Some(address.into()));
    }
}
#[test]
fn pending_contact_cannot_follow_a_replacement_or_leave_view() {
    let s = fixture_session([300, 400]);
    for id in [30157, 30158] {
        let npc = packet::NpcInfo::fixture(id, 318, 400, 350, 2);
        s.entities.lock().unwrap().upsert(npc).unwrap();
        s.contact(id).unwrap();
    }
    let (old, new) = {
        let q = s.commands.lock().unwrap();
        (q[0].dialog_revision.unwrap(), q[1].dialog_revision.unwrap())
    };
    let mut movement = s.movement().unwrap();
    let entities = s.entities.lock().unwrap();
    let mut dialog = s.dialog.lock().unwrap();
    assert!(!dialog.allow_write(old, Some(movement), &entities));
    assert_eq!(dialog.view.npc, 30158);
    assert!(dialog.allow_write(new, Some(movement), &entities));
    movement.location.x -= 1;
    assert!(!dialog.allow_write(new, Some(movement), &entities));
    assert!(!dialog.view.visible && !dialog.view.awaiting);
}
#[test]
fn quest_reply_requires_the_original_movement_epoch_even_at_the_same_tile() {
    for changed in [false, true] {
        let s = fixture_session([300, 400]);
        let npc = packet::NpcInfo::fixture(30157, 300, 401, 350, 2);
        s.entities.lock().unwrap().upsert(npc).unwrap();
        s.contact(30157).unwrap();
        s.commands.lock().unwrap().clear();
        for (kind, link, text) in [(2, 17, "Permit"), (100, 255, "")] {
            let mut bytes = crate::dialog::answer(link, text, 127).unwrap();
            bytes[11] = kind;
            s.dialog
                .lock()
                .unwrap()
                .receive(crate::dialog::Message::decode(&bytes).unwrap())
                .unwrap();
        }
        let page = s.dialog();
        if changed {
            s.movement.lock().unwrap().snapshot.as_mut().unwrap().epoch += 1;
            assert!(s.answer(page.revision, 17, "").is_err());
            assert!(s.commands.lock().unwrap().is_empty());
            s.answer(page.revision, 255, "").unwrap();
        } else {
            s.answer(page.revision, 17, "").unwrap();
        }
        let q = s.commands.lock().unwrap();
        assert_eq!(q.len(), 1);
        assert_eq!(q[0].bytes[10], if changed { 255 } else { 17 });
        let revision = q[0].dialog_revision;
        drop(q);
        if changed {
            assert!(revision.is_none());
        } else {
            let revision = revision.unwrap();
            let current = s.movement().unwrap();
            let entities = s.entities.lock().unwrap();
            let mut dialog = s.dialog.lock().unwrap();
            assert!(dialog.allow_write(revision, Some(current), &entities));
            let mut corrected = current;
            corrected.epoch += 1;
            assert!(!dialog.allow_write(revision, Some(corrected), &entities));
            assert!(!dialog.view.awaiting);
        }
    }
}

#[test]
fn rapid_clicks_distinguish_stale_or_busy_from_invalid_requests() {
    let session = fixture_session([300, 400]);
    let revision = session.status(None).unwrap().revision;
    let stale = revision.wrapping_add(1);
    let points = [1, 0, 0, 0];
    for result in [
        session.allocate(stale, points),
        session.item_request(stale, 1, 4, 0),
    ] {
        assert!(matches!(result, Err(crate::NetError::InputBusy(_))));
    }
    assert!(matches!(
        session.item_request(revision, 1, 4, 0),
        Err(crate::NetError::Protocol(_))
    ));
    assert!(session.commands.lock().unwrap().is_empty());
    for _ in 0..16 {
        session
            .queue(crate::items::allocate(points, 1).unwrap())
            .unwrap();
    }
    assert!(matches!(
        session.queue(crate::items::allocate(points, 1).unwrap()),
        Err(crate::NetError::InputBusy(_))
    ));
    assert_eq!(session.commands.lock().unwrap().len(), 16);
}

#[test]
fn transformation_uses_local_spell_and_server_appearance_until_restored() {
    let session = fixture_session([300, 400]);
    session.set_spell_sorts([(1350, 4, 19), (1350, 3, 19), (1270, 0, 19)].into_iter());
    let mut spell = crate::combat::SpellEffect {
        actor: 42,
        skill: 1350,
        level: 4,
        position: [300, 400],
        source_position: None,
        targets: vec![],
        raw: vec![],
    };
    let look = |value: u64| {
        let mut packet = [0; 36];
        packet[..4].copy_from_slice(&[36, 0, 0xf9, 3]);
        packet[4] = 42;
        packet[8] = 1;
        packet[12] = 12;
        packet[16..24].copy_from_slice(&value.to_le_bytes());
        session.state.lock().unwrap().receive(&packet).unwrap();
    };
    session.state.lock().unwrap().observe_spell(&spell);
    spell.actor = 43;
    spell.skill = 1270;
    session.state.lock().unwrap().observe_spell(&spell);
    assert!(session.status(None).unwrap().form_cast.is_none());
    look(2_670_001_003);
    let status = session.status(None).unwrap();
    assert_eq!(status.active_form(), Some(267));
    assert!(matches!(status.form_cast, Some((1350, 4, _))));
    look(2_670_001_003);
    assert_eq!(session.status(None).unwrap().form_cast, status.form_cast);
    spell.actor = 42;
    spell.skill = 1000;
    session.state.lock().unwrap().observe_spell(&spell);
    assert_eq!(session.status(None).unwrap().form_cast, status.form_cast);
    spell.skill = 1350;
    spell.level = 3;
    session.state.lock().unwrap().observe_spell(&spell);
    assert!(matches!(
        session.status(None).unwrap().form_cast,
        Some((1350, 3, _))
    ));
    session.restore_appearance(267).unwrap();
    assert!(session.commands.lock().unwrap().is_empty());
    look(1003);
    let sent = Instant::now() - Duration::from_secs(1);
    session.state.lock().unwrap().sent_form_cast = Some((1270, 0, sent));
    spell.skill = 1000;
    session.state.lock().unwrap().observe_spell(&spell);
    assert!(session.status(None).unwrap().form_cast.is_none());
    look(2_670_001_003);
    let (id, level, start) = session.status(None).unwrap().form_cast.unwrap();
    assert_eq!((id, level), (1270, 0));
    assert!(start > sent);
    let ready = start + Duration::from_secs(30);
    session
        .restore_appearance_at(267, ready - Duration::from_millis(1))
        .unwrap();
    session.restore_appearance_at(207, ready).unwrap();
    assert!(session.commands.lock().unwrap().is_empty());
    session.restore_appearance_at(267, ready).unwrap();
    session.restore_appearance_at(267, ready).unwrap();
    let mut queue = session.commands.lock().unwrap();
    assert_eq!(queue.len(), 1);
    let command = queue.pop_front().unwrap();
    drop(queue);
    assert_eq!(command.restore_form, Some((3, 267)));
    let action = packet::Action::decode(&command.bytes).unwrap();
    assert_eq!(
        (
            action.identity,
            action.subtype,
            action.data,
            action.x,
            action.y,
            action.facing
        ),
        (42, 118, 0, 0, 0, 0)
    );
    assert_eq!(session.status(None).unwrap().active_form(), Some(267));
    for value in [1003, 980_001_003, 990_001_003] {
        look(value);
        let status = session.status(None).unwrap();
        assert!(status.form_cast.is_none() && status.active_form().is_none());
    }
}

#[test]
fn dead_and_ghost_reject_item_actions_before_dispatch() {
    let session = fixture_session([300, 400]);
    let mut packet = [0; 36];
    packet[..4].copy_from_slice(&[36, 0, 0xf9, 3]);
    packet[4] = 42;
    packet[8] = 1;
    packet[12] = 26;
    for flags in [0x20_u64, 0x420, 0x400] {
        packet[16..24].copy_from_slice(&flags.to_le_bytes());
        session.state.lock().unwrap().receive(&packet).unwrap();
        for (kind, slot) in [(3, 0), (4, 0), (4, 4), (6, 4)] {
            assert_eq!(
                session
                    .item_request(0, 1, kind, slot)
                    .unwrap_err()
                    .to_string(),
                "Cannot perform that action while dead."
            );
        }
    }
}

fn fixture_session(position: [u16; 2]) -> Session {
    let (_sender, events) = mpsc::sync_channel(1);
    let mut state = crate::state::State::default();
    state
        .initialize(packet::UserInfo {
            identity: 42,
            name: "Fixture".into(),
            mate: String::new(),
            lookface: 1003,
            level: 130,
            profession: 15,
            hair: 0,
            health: 100,
            raw: vec![0; 75],
        })
        .unwrap();
    let mut movement = crate::movement::Movement::default();
    movement.snapshot = Some(crate::movement::Snapshot {
        identity: 42,
        location: packet::WorldLocation {
            map: 1015,
            x: position[0],
            y: position[1],
            facing: 0,
        },
        epoch: 3,
        step: None,
        previous_step: None,
        sent: 0,
        confirmed: None,
        social: None,
        social_echo: None,
    });
    Session {
        encoding: crate::profile::TextEncoding::Gbk,
        repeat: Arc::new(Mutex::new(None)),
        telemetry: Arc::new(Mutex::new(crate::telemetry::Telemetry::default())),
        state: Arc::new(Mutex::new(state)),
        creation: Arc::new(Mutex::new(crate::creation::Credentials::default())),
        events,
        cancelled: Arc::new(AtomicBool::new(false)),
        socket: Arc::new(Mutex::new(None)),
        packets: Arc::new(AtomicU64::new(0)),
        entities: Arc::new(Mutex::new(crate::entities::Entities::default())),
        movement: Arc::new(Mutex::new(movement)),
        intent: Arc::new(Mutex::new(None)),
        dialog: Arc::new(Mutex::new(crate::dialog::Conversation::default())),
        commands: Arc::new(Mutex::new(std::collections::VecDeque::new())),
        paused: Arc::new(AtomicBool::new(false)),
        portals: Arc::new(Mutex::new(crate::portals::Portals::default())),
        chase: Arc::new(Mutex::new(None)),
        grid: Arc::new(Mutex::new(None)),
    }
}
#[test]
fn long_route_waits_for_each_workers_last_step_before_advancing() {
    use crate::movement::{Plan, StepTiming};
    let session = fixture_session([100, 100]);
    let mut now = Instant::now();
    let mut sent = 0;
    let route: Vec<_> = (101..=656).map(|x| [x, 100]).collect();
    for cells in route.chunks(crate::pathing::MAXIMUM_ROUTE) {
        let idle = session.idle_movement().unwrap();
        let plan = Plan::Route {
            epoch: idle.epoch,
            from: idle.destination(),
            cells: cells.to_vec(),
            running: true,
            durations: [StepTiming::from_frames(10, 20); 4],
        };
        assert!(session.plan(plan).unwrap());
        // Multiple redraws before the worker takes the plan must not skip it.
        for _ in 0..8 {
            assert!(session.movement().unwrap().step.is_none());
            assert!(session.idle_movement().is_none());
        }
        let plan = session.intent.lock().unwrap().take().unwrap();
        session.movement.lock().unwrap().plan(plan).unwrap();
        assert!(session.idle_movement().is_none());
        for cell in cells {
            let packet = session
                .movement
                .lock()
                .unwrap()
                .advance(now, sent)
                .unwrap()
                .unwrap();
            assert_eq!(&packet[2..4], &1005u16.to_le_bytes());
            assert_eq!(session.movement().unwrap().destination(), *cell);
            assert!(session.idle_movement().is_none());
            sent += 1;
            now += std::time::Duration::from_millis(200);
        }
        assert!(
            session
                .movement
                .lock()
                .unwrap()
                .advance(now, sent)
                .unwrap()
                .is_none()
        );
    }
    assert_eq!(sent, 556);
    assert_eq!(session.idle_movement().unwrap().destination(), [656, 100]);
    session.paused.store(true, Ordering::Relaxed);
    assert!(session.idle_movement().is_none());
}

#[test]
fn locked_equipment_can_be_offered_to_a_trade_partner() {
    use crate::trade::TradePacket;
    let s = fixture_session([300, 400]);
    let mut state = s.state.lock().unwrap();
    state.apply_trade_buddy(crate::friends::TradeBuddyPacket {
        identity: 55,
        action: 5,
        online: true,
        minutes_left: 0,
        extra: 0,
        name: "Partner".into(),
    });
    state.apply_trade(
        TradePacket {
            action: 3,
            param: 55,
        },
        Some("Partner".into()),
    );
    for flags in [1, 3] {
        let mut raw = [0; 44];
        raw[38] = flags;
        state
            .item(packet::ItemInfo {
                identity: 1234,
                kind: 480339,
                mode: 1,
                slot: 0,
                color: 3,
                raw,
            })
            .unwrap();
        drop(state);
        s.trade_action(6, 1234).unwrap();
        let packet = s.commands.lock().unwrap().pop_front().unwrap().bytes;
        assert_eq!(packet, TradePacket::encode(6, 1234));
        state = s.state.lock().unwrap();
        assert_eq!(state.trade.own_items, [1234]);
        state.apply_trade(
            TradePacket {
                action: 11,
                param: 1234,
            },
            None,
        );
        assert!(state.trade.own_items.is_empty());
        assert!(state.snapshot().unwrap().items[0].locked());
    }
}

#[test]
fn shop_confirmation_hawk_and_price_round_trip() {
    let s = fixture_session([300, 400]);
    assert!(s.send_chat(2104, "大家", "hello").is_err());
    {
        let mut state = s.state.lock().unwrap();
        state.set_booth(555, true, "Fixture".into());
        state
            .item(packet::ItemInfo {
                identity: 1234,
                kind: 120249,
                mode: 1,
                slot: 0,
                color: 3,
                raw: [0; 44],
            })
            .unwrap();
    }
    assert!(s.send_chat(2104, "大家", &"中".repeat(33)).is_err());
    s.send_chat(2104, "大家", "hello").unwrap();
    let talk =
        crate::creation::Talk::decode(&s.commands.lock().unwrap().pop_front().unwrap().bytes)
            .unwrap();
    assert_eq!((talk.channel, talk.recipient.as_str()), (2104, "大家"));
    s.state.lock().unwrap().sent_chat(talk).unwrap();
    let status = s.status(None).unwrap();
    assert_eq!(status.booth.hawk, "hello");
    assert!(status.messages.is_empty());
    for flags in [1, 2, 3] {
        let mut item = status
            .items
            .iter()
            .find(|i| i.identity == 1234)
            .unwrap()
            .clone();
        item.raw[38] = flags;
        s.state.lock().unwrap().item(item).unwrap();
        for kind in [22, 29] {
            assert_eq!(
                s.booth_item_action(kind, 1234, 100_000)
                    .unwrap_err()
                    .to_string(),
                crate::booth::LOCK_WARNING
            );
        }
        assert!(s.commands.lock().unwrap().is_empty());
    }
    s.state
        .lock()
        .unwrap()
        .item(
            status
                .items
                .iter()
                .find(|i| i.identity == 1234)
                .unwrap()
                .clone(),
        )
        .unwrap();
    for kind in [22, 29] {
        assert!(s.booth_item_action(kind, 1234, 0).is_err());
        s.booth_item_action(kind, 1234, 123456).unwrap();
        assert!(s.booth_item_action(kind, 1234, 123456).is_err());
        let ack =
            crate::items::Action::decode(&s.commands.lock().unwrap().pop_front().unwrap().bytes)
                .unwrap();
        assert_eq!(
            (ack.identity, ack.parameter, ack.kind),
            (1234, 123456, kind.into())
        );
        let mut state = s.state.lock().unwrap();
        assert!(state.booth.items.is_empty());
        state.item_action(ack).unwrap();
        assert!(state.booth.pending.is_empty());
        assert_eq!(state.booth.items[0].is_emoney(), kind == 29);
        state
            .item_action(crate::items::Action {
                kind: 23,
                parameter: 555,
                ..ack
            })
            .unwrap();
    }
    s.booth_item_action(22, 1234, 1).unwrap();
    let mut state = s.state.lock().unwrap();
    state
        .expire_listings(Instant::now() + std::time::Duration::from_secs(9))
        .unwrap();
    assert!(state.booth.items.is_empty() && state.booth.pending.is_empty());
    assert!(!state.snapshot().unwrap().system_notices.is_empty());
}
#[test]
fn cp_purchase_rechecks_bag_space_and_listing_at_confirmation() {
    let s = fixture_session([300, 400]);
    s.entities
        .lock()
        .unwrap()
        .upsert(packet::NpcInfo::fixture(555, 301, 400, 406, 14))
        .unwrap();
    let item = |identity, slot| packet::ItemInfo {
        identity,
        kind: 410003,
        mode: 1,
        slot,
        color: 3,
        raw: [0; 44],
    };
    let listing = crate::booth::BoothItem::listing(&item(1234, 0), 555, 25, true);
    {
        let mut state = s.state.lock().unwrap();
        let mut buyer = state.snapshot().unwrap().character;
        buyer.raw[18..22].copy_from_slice(&25u32.to_le_bytes());
        state.initialize(buyer).unwrap();
        state.set_booth(555, false, "Seller".into());
        state.apply_booth_item(listing.clone());
        for id in 1..=39 {
            state.item(item(id, 0)).unwrap();
        }
        state.item(item(40, 4)).unwrap();
    }
    // An equipped weapon does not consume the last bag slot.
    s.buy_listing(&listing).unwrap();
    let command = s.commands.lock().unwrap().pop_front().unwrap();
    assert_eq!(
        command.bytes,
        crate::booth::encode_booth_action(24, 1234, 555)
    );
    let before = s.status(None).unwrap();
    assert_eq!(before.attributes[&30], 25);
    assert_eq!(
        before.booth.items.as_slice(),
        std::slice::from_ref(&listing)
    );
    assert!(!before.items.iter().any(|i| i.identity == 1234));

    let mut changed = listing.clone();
    changed.mode = 1;
    s.state.lock().unwrap().apply_booth_item(changed);
    assert_eq!(
        s.buy_listing(&listing).unwrap_err().to_string(),
        "This listing changed. Review it again."
    );
    {
        let mut state = s.state.lock().unwrap();
        state.apply_booth_item(listing.clone());
        state.item(item(41, 0)).unwrap();
    }
    assert_eq!(
        s.buy_listing(&listing).unwrap_err().to_string(),
        "Finish trading and make room in your inventory."
    );
    assert!(s.commands.lock().unwrap().is_empty());
}

#[test]
fn arriving_buyer_sees_the_stall_and_cannot_reuse_its_flag() {
    let s = fixture_session([300, 400]);
    let flag = packet::NpcInfo::fixture(88, 298, 400, 1086, 16);
    s.entities.lock().unwrap().upsert(flag).unwrap();
    assert_eq!(s.booth_target(88).unwrap(), [300, 400]);
    let mut bytes = vec![0; 35];
    bytes[0] = 35;
    bytes[2..4].copy_from_slice(&1109u16.to_le_bytes());
    bytes[4..8].copy_from_slice(&555u32.to_le_bytes());
    bytes[8..12].copy_from_slice(&120249u32.to_le_bytes());
    bytes[16..18].copy_from_slice(&301u16.to_le_bytes());
    bytes[18..20].copy_from_slice(&400u16.to_le_bytes());
    bytes[20..22].copy_from_slice(&406u16.to_le_bytes());
    bytes[22] = 14;
    bytes[26..28].copy_from_slice(&[1, 6]);
    bytes[28..34].copy_from_slice(b"Seller");
    let mat = packet::NpcInfo::decode(&bytes).unwrap();
    assert_eq!((mat.x, mat.y, mat.lookface, mat.kind), (301, 400, 406, 14));
    assert_eq!(mat.name.as_deref(), Some("Seller"));
    assert_eq!(mat.raw, bytes);
    bytes[27] = 7;
    assert!(packet::NpcInfo::decode(&bytes).is_err());
    s.entities.lock().unwrap().upsert(mat).unwrap();
    assert!(s.booth_target(88).is_err());
    assert!(s.booth_open(88).is_err());
    assert!(s.commands.lock().unwrap().is_empty());
    s.entities.lock().unwrap().remove_npc(555);
    s.booth_open(88).unwrap();
    let q = s.commands.lock().unwrap();
    let setup = packet::Action::decode(&q[0].bytes).unwrap();
    let face = packet::Action::decode(&q[1].bytes).unwrap();
    assert_eq!(
        (setup.subtype, setup.x, setup.y, setup.facing),
        (111, 301, 400, 6)
    );
    assert_eq!(
        (face.subtype, face.x, face.y, face.facing),
        (79, 300, 400, 6)
    );
}
#[test]
fn owner_booth_blocks_jumps_keeps_actions_and_leaves_with_114() {
    use crate::movement::Plan;
    let s = fixture_session([300, 400]);
    let ack = packet::Action {
        timestamp: 0,
        identity: 42,
        data: 555,
        x: 301,
        y: 400,
        facing: 6,
        subtype: 111,
    };
    s.state.lock().unwrap().booth_action(ack);
    s.entities
        .lock()
        .unwrap()
        .ensure_booth(ack, "Fixture".into())
        .unwrap();
    let jump = || Plan::Jump {
        epoch: 3,
        from: [300, 400],
        to: [302, 400],
        facing: 6,
        duration: std::time::Duration::from_millis(500).into(),
    };
    assert!(!s.plan(jump()).unwrap());
    assert!(
        s.plan(Plan::Face {
            epoch: 3,
            facing: 1
        })
        .unwrap()
    );
    assert!(
        s.plan(Plan::Social {
            epoch: 3,
            action: crate::social::Social::Wave,
        })
        .unwrap()
    );
    assert_eq!(s.npcs(None).unwrap().npcs[0].lookface, 406);
    s.booth_close().unwrap();
    assert!(s.npcs(None).unwrap().npcs.is_empty());
    assert!(s.plan(jump()).unwrap());
    let bytes = s.commands.lock().unwrap().pop_front().unwrap().bytes;
    assert_eq!(packet::Action::decode(&bytes).unwrap().subtype, 114);
}
#[test]
fn pickup_queues_stop_and_pickup_packet_without_deadlocking() {
    let session = fixture_session([300, 400]);
    let mut raw = vec![0; 20];
    raw[0] = 20;
    raw[2..4].copy_from_slice(&1101_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&777_u32.to_le_bytes());
    raw[8..12].copy_from_slice(&1_090_010_u32.to_le_bytes());
    raw[12..14].copy_from_slice(&300_u16.to_le_bytes());
    raw[14..16].copy_from_slice(&400_u16.to_le_bytes());
    raw[18] = 1;
    let item = crate::ground::Item::decode(&raw).unwrap();
    let target = item.target();
    session.state.lock().unwrap().ground(item).unwrap();

    for stale in [
        crate::ground::Target { color: 1, ..target },
        crate::ground::Target { kind: 2, ..target },
        crate::ground::Target {
            position: [301, 400],
            ..target
        },
    ] {
        assert!(session.pickup(stale).is_err());
        assert!(session.commands.lock().unwrap().is_empty());
    }
    session.pickup(target).unwrap();
    assert!(matches!(
        *session.intent.lock().unwrap(),
        Some(crate::movement::Plan::Stop { epoch: 3 })
    ));
    let queued = session.commands.lock().unwrap().pop_front().unwrap().bytes;
    assert_eq!(queued.len(), 20);
    assert_eq!(packet::word(&queued, 2).unwrap(), 1101);
    assert_eq!(packet::dword(&queued, 4).unwrap(), 777);
    assert_eq!(queued[18], 3);

    // Dead state must fail cleanly without deadlocking.
    let mut dead_attr = vec![0; 36];
    dead_attr[..2].copy_from_slice(&36_u16.to_le_bytes());
    dead_attr[2..4].copy_from_slice(&1017_u16.to_le_bytes());
    dead_attr[4..8].copy_from_slice(&42_u32.to_le_bytes());
    dead_attr[8..12].copy_from_slice(&1_u32.to_le_bytes());
    dead_attr[12..16].copy_from_slice(&26_u32.to_le_bytes());
    dead_attr[16..24].copy_from_slice(&0x20_u64.to_le_bytes());
    session.state.lock().unwrap().receive(&dead_attr).unwrap();
    assert!(session.pickup(target).is_err());
}
#[test]
fn stop_plan_does_not_reacquire_character_state_lock() {
    let session = fixture_session([300, 400]);
    let _guard = session.state.lock().unwrap();
    session.stop();
    assert!(matches!(
        *session.intent.lock().unwrap(),
        Some(crate::movement::Plan::Stop { epoch: 3 })
    ));
}
mod modern;
mod tls_fixture;
