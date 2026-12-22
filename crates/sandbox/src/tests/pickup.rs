use super::*;
#[test]
fn pickup_waits_for_the_last_step_and_rejects_stale_context() {
    let mut movement = Snapshot {
        identity: 1,
        location: sandbox_net::packet::WorldLocation {
            map: 1002,
            x: 10,
            y: 10,
            facing: 0,
        },
        epoch: 7,
        step: None,
        previous_step: None,
        sent: 0,
        confirmed: None,
        social: None,
        social_echo: None,
    };
    let target = sandbox_net::ground::Target {
        identity: 42,
        position: [11, 10],
        kind: 7,
        color: 2,
    };
    let intent = Intent::new(target, movement);
    assert_eq!(
        intent.poll(movement, Some(target), [11.0, 10.0]),
        State::Waiting
    );
    movement.location.x = 11;
    movement.step = Some(sandbox_net::movement::Step {
        from: [10, 10],
        from_facing: movement.location.facing,
        to: [11, 10],
        kind: sandbox_net::movement::Kind::Walk {
            running: true,
            right_foot: false,
        },
        started: Instant::now(),
        duration: Duration::from_millis(200),
        sequence: 1,
    });
    assert_eq!(
        intent.poll(movement, Some(target), [11.0, 10.0]),
        State::Waiting
    );
    movement.step = None;
    assert_eq!(
        intent.poll(movement, Some(target), [10.5, 10.0]),
        State::Waiting
    );
    assert_eq!(
        intent.poll(movement, Some(target), [11.0, 10.0]),
        State::Ready
    );
    assert_eq!(intent.poll(movement, None, [11.0, 10.0]), State::Cancelled);
    let booth = Booth {
        identity: 42,
        tile: [11, 10],
    };
    let visit = Intent::new(booth, movement);
    assert_eq!(visit.poll(movement, Some(booth), [11., 10.]), State::Ready);
    assert_eq!(
        visit.poll(
            movement,
            Some(Booth {
                tile: [12, 10],
                ..booth
            }),
            [11., 10.]
        ),
        State::Cancelled
    );
    assert_eq!(
        intent.poll(
            movement,
            Some(sandbox_net::ground::Target {
                position: [12, 10],
                ..target
            }),
            [11.0, 10.0]
        ),
        State::Cancelled
    );
    movement.epoch += 1;
    assert_eq!(
        intent.poll(movement, Some(target), [11.0, 10.0]),
        State::Cancelled
    );
    movement.epoch -= 1;
    movement.location.map = 1036;
    assert_eq!(
        intent.poll(movement, Some(target), [11.0, 10.0]),
        State::Cancelled
    );
}
