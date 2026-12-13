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
    let repeat = std::sync::Mutex::new(Some(crate::combat::Repeat {
        target: 400001,
        map: 1002,
        epoch: 7,
        interval: std::time::Duration::from_millis(500),
        next: std::time::Instant::now(),
    }));
    let magic = crate::combat::cast(1000001, 0, [20, 30], 1115, 0).unwrap();
    let commands = std::sync::Mutex::new(std::collections::VecDeque::from([
        crate::combat::attack(1000001, 400001, [20, 30]).unwrap(),
        magic.clone(),
        crate::combat::shoot(1000001, 400001, [20, 30]).unwrap(),
    ]));
    super::cancel_attacks(&repeat, &commands);
    assert!(repeat.lock().unwrap().is_none());
    assert_eq!(
        commands.lock().unwrap().iter().collect::<Vec<_>>(),
        vec![&magic]
    );
}
use super::*;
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
        assert_eq!(request.target, address);
        assert_eq!(request.game_override, Some(address));
    }
}
