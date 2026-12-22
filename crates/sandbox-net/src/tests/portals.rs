use super::*;
use crate::{
    movement::{Kind, Step},
    packet::WorldLocation,
};
use std::time::Duration;
#[test]
fn arrival_is_latched_and_reentry_fires_once_between_steps() {
    let now = Instant::now();
    let mut state = Snapshot {
        identity: 1,
        location: WorldLocation {
            map: 1002,
            x: 10,
            y: 10,
            facing: 0,
        },
        epoch: 3,
        step: None,
        previous_step: None,
        sent: 0,
        confirmed: None,
        social: None,
        social_echo: None,
    };
    let mut gates = Portals::default();
    gates.configure(state, vec![[10, 10]]).unwrap();
    assert!(gates.poll(state, now).is_none());
    state.location.x = 12;
    assert!(gates.poll(state, now).is_none());
    state.location.x = 11;
    state.step = Some(Step {
        from: [12, 10],
        from_facing: state.location.facing,
        to: [11, 10],
        kind: Kind::Walk {
            running: true,
            right_foot: false,
        },
        started: now,
        duration: Duration::from_millis(200),
        sequence: 1,
    });
    assert!(
        gates
            .poll(state, now + Duration::from_millis(199))
            .is_none()
    );
    assert_eq!(
        gates.poll(state, now + Duration::from_millis(200)),
        Some([10, 10])
    );
    assert!(gates.poll(state, now + Duration::from_secs(3)).is_none());
    state.epoch = 4;
    state.location.x = 12;
    gates.poll(state, now + Duration::from_secs(3));
    state.location.x = 10;
    assert_eq!(
        gates.poll(state, now + Duration::from_secs(3)),
        Some([10, 10])
    );
    state.location.map = 1006;
    state.location.x = 12;
    gates.poll(state, now + Duration::from_secs(3));
    state.location.x = 10;
    assert!(gates.poll(state, now + Duration::from_secs(3)).is_none());
}
