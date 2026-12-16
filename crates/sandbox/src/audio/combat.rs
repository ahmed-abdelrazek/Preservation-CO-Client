use sandbox_net::combat::Event;
use std::time::Instant;

pub(super) struct Cue {
    pub due: Instant,
    pub path: String,
    pub missile: Option<(u64, Instant)>,
}

pub(super) fn swing(event: &Event, hero: u32) -> Option<u32> {
    let attack = match event {
        Event::AttackStarted(p) if p.actor == hero => p,
        Event::Interaction(p) if p.actor != hero => p,
        _ => return None,
    };
    matches!(attack.kind, 2 | 25).then_some(attack.actor)
}

#[test]
fn swings_play_once_for_local_and_remote_attacks() {
    let packet = |actor, kind| sandbox_net::combat::Interaction {
        timestamp: 0,
        actor,
        target: 3,
        position: [0, 0],
        kind,
        value: 0,
        extra: 0,
        raw: vec![],
    };
    for kind in [2, 25] {
        assert_eq!(swing(&Event::AttackStarted(packet(1, kind)), 1), Some(1));
        assert_eq!(swing(&Event::Interaction(packet(1, kind)), 1), None);
        assert_eq!(swing(&Event::Interaction(packet(2, kind)), 1), Some(2));
    }
    assert_eq!(swing(&Event::Interaction(packet(2, 14)), 1), None);
}
