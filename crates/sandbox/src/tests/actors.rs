use super::*;
#[test]
fn level_up_event_matches_only_the_local_actor_and_effect() {
    use sandbox_net::combat::{Event, RoleEffect};
    let make = |actor: u32, name: &str| {
        Event::RoleEffect(RoleEffect {
            actor,
            command: 10,
            names: vec![name.to_owned()],
            raw: Vec::new(),
        })
    };
    let up = sandbox_net::state::LEVEL_UP_EFFECT;
    assert!(is_local_level_up(&make(7, up), 7));
    assert!(!is_local_level_up(&make(8, up), 7));
    assert!(!is_local_level_up(&make(7, "other"), 7));
    assert!(!is_local_level_up(&make(0, up), 0));
}
#[test]
fn volleys_split_damage_over_level_plus_two_hits_with_the_remainder_last() {
    let hits = volley(100, 3);
    assert_eq!(hits.len(), 5);
    assert_eq!(hits.iter().map(|h| h.1).sum::<u32>(), 100);
    assert_eq!(hits[0], (0., 20));
    assert!((hits[4].0 - 0.6).abs() < 1e-6);
    let uneven = volley(10, 0);
    assert_eq!(uneven.iter().map(|h| h.1).collect::<Vec<_>>(), vec![5, 5]);
    let tiny = volley(1, 2);
    assert_eq!(tiny.iter().map(|h| h.1).sum::<u32>(), 1);
    assert_eq!(tiny.last().unwrap().1, 1);
    assert_eq!(volley(0, 40).len(), 32);
}
#[test]
fn playback_zero_and_flagged_records_have_no_presentation() {
    let record = |playback: u32, flags: u8, action: u32| {
        let mut raw = vec![0_u8; 1584];
        raw[140..144].copy_from_slice(&playback.to_le_bytes());
        raw[144..148].copy_from_slice(&action.to_le_bytes());
        raw[75] = flags;
        sandbox_data::magic::Definition {
            identity: 1,
            level: 3,
            name: "Synthetic".into(),
            raw,
        }
    };
    assert!(shows_presentation(&record(1, 0, 903)));
    assert!(shows_presentation(&record(3, 0x0f, 401)));
    assert!(!shows_presentation(&record(0, 0, 903)));
    assert!(!shows_presentation(&record(1, 0x10, 630)));
    // RapidFire numbers use the split schedule; ordinary spells show at once.
    let mut scene = Scene::default();
    let mut catalog = sandbox_data::magic::Catalog {
        records: Default::default(),
    };
    catalog.records.insert((8000, 3), record(1, 0, 800));
    catalog.records.insert((1150, 3), record(2, 0, 903));
    scene.magic = Some(std::sync::Arc::new(catalog));
    let spell = |skill| sandbox_net::combat::SpellEffect {
        source_position: None,
        actor: 1,
        position: [0, 0],
        skill,
        level: 3,
        targets: vec![(7, 100, 0), (8, 40, 0)],
        raw: Vec::new(),
    };
    let rapid = scene.spell_numbers(&spell(8000));
    assert_eq!(rapid.len(), 5);
    assert!(rapid.iter().all(|n| n.0 == 7));
    assert_eq!(
        scene.spell_numbers(&spell(1150)),
        vec![(7, 100, 0.), (8, 40, 0.)]
    );
    // Unknown skills fall back to the plain list.
    assert_eq!(scene.spell_numbers(&spell(9)).len(), 2);
}
#[test]
fn the_active_xp_indicator_is_a_screen_anchored_looping_effect_with_a_steady_clock() {
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    assert!(scene.visuals().is_empty());
    let t0 = Instant::now();
    scene.set_xp_fire(Some(20_000), t0);
    let first = scene.visuals();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].name, crate::xp_timer::FIRE_EFFECT);
    assert_eq!(first[0].xp_fire, Some(20_000));
    assert!(first[0].looping && first[0].visible && first[0].fixed_position.is_none());
    assert_eq!(first[0].actor, 42);
    // Draining moves it but never restarts the effect's animation clock.
    scene.set_xp_fire(Some(12_000), t0 + std::time::Duration::from_secs(8));
    let later = scene.visuals();
    assert_eq!(later[0].xp_fire, Some(12_000));
    assert_eq!(later[0].started, first[0].started);
    // Turning it off removes it; turning it on again starts a fresh clock.
    scene.set_xp_fire(None, t0 + std::time::Duration::from_secs(9));
    assert!(scene.visuals().is_empty());
    let again = t0 + std::time::Duration::from_secs(10);
    scene.set_xp_fire(Some(20_000), again);
    assert_eq!(scene.visuals()[0].started, again);
    // It never leaks into the status-effect or spell visuals.
    assert_eq!(scene.visuals().len(), 1);
}
#[test]
fn the_intone_effect_plays_for_the_local_hero_when_the_cast_is_sent() {
    let record = |intone: &[u8]| {
        let mut raw = vec![0_u8; 1584];
        raw[140..144].copy_from_slice(&1_u32.to_le_bytes());
        raw[468..468 + intone.len()].copy_from_slice(intone);
        sandbox_data::magic::Definition {
            identity: 1045,
            level: 3,
            name: "Synthetic".into(),
            raw,
        }
    };
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    let mut catalog = sandbox_data::magic::Catalog {
        records: Default::default(),
    };
    catalog.records.insert((1045, 3), record(b"Intone-1"));
    catalog.records.insert((1046, 0), record(b"NULL"));
    scene.magic = Some(std::sync::Arc::new(catalog));
    let cue = |actor, skill, level| {
        (
            1,
            Instant::now(),
            sandbox_net::combat::Event::CastStarted {
                actor,
                skill,
                level,
            },
        )
    };
    scene.events.push(cue(42, 1045, 3));
    let visuals = scene.visuals();
    assert_eq!(visuals.len(), 1);
    assert_eq!(visuals[0].name, "Intone-1");
    assert_eq!(visuals[0].actor, 42);
    assert!(!visuals[0].looping && visuals[0].visible);
    // Another caster, an unknown record, a NULL name: nothing is shown.
    for event in [cue(43, 1045, 3), cue(42, 9999, 0), cue(42, 1046, 0)] {
        scene.events = vec![event];
        assert!(scene.visuals().is_empty());
    }
    // The cue is not tied to the spell's playback type or flags.
    let mut flagged = record(b"Intone-1");
    flagged.raw[140..144].copy_from_slice(&0_u32.to_le_bytes());
    flagged.raw[75] = 0x10;
    let mut catalog = sandbox_data::magic::Catalog {
        records: Default::default(),
    };
    catalog.records.insert((1045, 3), flagged);
    scene.magic = Some(std::sync::Arc::new(catalog));
    scene.events = vec![cue(42, 1045, 3)];
    assert_eq!(scene.visuals().len(), 1);
}
#[test]
fn projectile_spells_fly_from_the_caster_and_hide_after_arrival() {
    let definition = |playback: u32| {
        let mut raw = vec![0_u8; 1584];
        raw[140..144].copy_from_slice(&playback.to_le_bytes());
        raw[1508..1515].copy_from_slice(b"huojian");
        sandbox_data::magic::Definition {
            identity: 10100,
            level: 0,
            name: "Arrow".into(),
            raw,
        }
    };
    let spell = sandbox_net::combat::SpellEffect {
        source_position: Some([10, 10]),
        actor: 42,
        position: [20, 10],
        skill: 10100,
        level: 0,
        targets: vec![(7, 5, 0)],
        raw: Vec::new(),
    };
    let scene = Scene::default();
    let now = Instant::now();
    // Only playback 2 records produce a missile.
    assert!(
        scene
            .projectile_visuals(&spell, now, &definition(1))
            .is_empty()
    );
    let flying = scene.projectile_visuals(&spell, now, &definition(2));
    assert_eq!(flying.len(), 1);
    let visual = &flying[0];
    assert_eq!(visual.name, "huojian");
    assert!(visual.looping && visual.visible);
    assert_eq!(visual.fixed_position, Some([10., 10.]));
    // At launch the missile sits 50 px above the caster's ground point.
    assert!(visual.offset[1] < 0. && visual.offset[1] >= -50.);
    // Well after arrival it is hidden but still reported so its asset loads.
    let landed = scene.projectile_visuals(
        &spell,
        now - std::time::Duration::from_secs(30),
        &definition(2),
    );
    assert_eq!(landed.len(), 1);
    assert!(!landed[0].visible);
    // The same path gives the effect-time the hit delay uses.
    let (_, _, distance) = scene.flight(&spell, &definition(2)).unwrap();
    assert!(crate::projectile::arrival(distance) > 0.);
    // A caster with no known position cannot be placed: no missile, no panic.
    let unknown = sandbox_net::combat::SpellEffect {
        source_position: None,
        ..spell
    };
    assert!(
        scene
            .projectile_visuals(&unknown, now, &definition(2))
            .is_empty()
    );
}
#[test]
fn fall_direction_follows_the_native_front_side_and_back_rule() {
    // Victim faces 0 and is struck while the attacker-to-victim direction is...
    assert_eq!(death_direction(0, 0), 2);
    assert_eq!(death_direction(1, 0), 2);
    assert_eq!(death_direction(7, 0), 2);
    assert_eq!(death_direction(2, 0), 3);
    assert_eq!(death_direction(6, 0), 4);
    assert_eq!(death_direction(3, 0), 1);
    assert_eq!(death_direction(4, 0), 1);
    assert_eq!(death_direction(5, 0), 1);
    // The rule depends only on the relative direction.
    assert_eq!(death_direction(5, 3), 3);
    assert_eq!(death_direction(1, 3), 4);
    assert_eq!(death_direction(0, 4), 1);
}
fn interaction(
    attacker: u32,
    victim: u32,
    kind: u16,
    value: u32,
) -> sandbox_net::combat::Interaction {
    sandbox_net::combat::Interaction {
        timestamp: 0,
        actor: attacker,
        target: victim,
        position: [0, 0],
        kind,
        value,
        extra: 0,
        raw: Vec::new(),
    }
}
fn event_at(
    sequence: u64,
    interaction: sandbox_net::combat::Interaction,
) -> (u64, Instant, sandbox_net::combat::Event) {
    (
        sequence,
        Instant::now(),
        sandbox_net::combat::Event::Interaction(interaction),
    )
}
#[test]
fn kills_fix_their_fall_clips_from_the_positions_known_at_receipt() {
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    let none = |_: [i32; 2]| true;
    // The hero is killed by an attacker whose position is unknown: default clips.
    scene
        .events
        .push(event_at(1, interaction(400001, 42, 14, 0)));
    scene.intake_deaths([10., 10.], 0, &none);
    assert_eq!(
        scene.death_actions(42),
        Fall::plain(Action::Dead, Action::Corpse)
    );
    // Unknown victims stay on the ordinary fall.
    assert_eq!(
        scene.death_actions(7),
        Fall::plain(Action::Dead, Action::Corpse)
    );
    for (direction, air, landed) in [
        (2, Action::DeadFront, Action::CorpseFront),
        (3, Action::DeadLeft, Action::CorpseLeft),
        (4, Action::DeadRight, Action::CorpseRight),
    ] {
        scene.deaths.insert(
            42,
            Death {
                direction,
                flight: None,
                delay_ms: 200,
            },
        );
        assert_eq!(scene.death_actions(42), Fall::plain(air, landed));
    }
    // Later hero movement does not change a fixed result.
    scene.intake_deaths([99., 99.], 5, &none);
    assert_eq!(scene.death_actions(42).air, Action::DeadRight);
    // A session reset (sequence numbers restart) forgets old results.
    scene.events = vec![event_at(1, interaction(400001, 43, 14, 0))];
    scene.deaths_seen = 5;
    scene.intake_deaths([10., 10.], 0, &none);
    assert!(!scene.deaths.contains_key(&42));
}
fn delay_table() -> std::sync::Arc<sandbox_data::action_delay::Table> {
    let entry =
        |key: u64, die: u32| format!("[{key}]\nWoundDelay=50\nBlockDelay=50\nDieDelay={die}\n\n");
    let text = [
        entry(11_000_401, 300),
        entry(31_500_401, 350),
        entry(11_611_401, 330),
    ]
    .concat();
    std::sync::Arc::new(sandbox_data::action_delay::Table::parse(text.as_bytes()).unwrap())
}
#[test]
fn creature_deaths_wait_for_the_attackers_die_delay_or_the_native_fallback() {
    let mut scene = Scene {
        local_identity: 42,
        action_delay: Some(delay_table()),
        hero_attacker: Attacker {
            lookface: 1001,
            right: 0,
            left: 0,
        },
        ..Default::default()
    };
    let at = |x: f32, y: f32| Some(([x, y], 0_u8));
    // Unarmed, body digit 1, adjacent: a record exists.
    assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 300);
    // Distance 2 has no record in this table: the native 200 ms fallback.
    assert_eq!(scene.die_delay(42, at(10., 10.), at(12., 10.)), 200);
    // The distance is Chebyshev: a diagonal neighbour is distance 1.
    assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 11.)), 300);
    // A bow (class 500) reaches distance 3.
    scene.hero_attacker.right = 500_003;
    assert_eq!(scene.die_delay(42, at(10., 10.), at(13., 10.)), 350);
    assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 200);
    // Two weapons use the two-weapon record; a shield or arrows in the left hand do not.
    scene.hero_attacker = Attacker {
        lookface: 1001,
        right: 420_239,
        left: 480_239,
    };
    assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 330);
    scene.hero_attacker.left = 900_109;
    assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 200);
    // Only bodies 1..4 appear natively; another digit has no record.
    scene.hero_attacker = Attacker {
        lookface: 1009,
        ..Default::default()
    };
    assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 200);
    // Unknown positions, an unknown attacker or no table: the fallback.
    scene.hero_attacker.lookface = 1001;
    assert_eq!(scene.die_delay(42, None, at(11., 10.)), 200);
    assert_eq!(scene.die_delay(7, at(10., 10.), at(11., 10.)), 200);
    scene.action_delay = None;
    assert_eq!(scene.die_delay(42, at(10., 10.), at(11., 10.)), 200);
}
#[test]
fn a_spell_is_not_a_swing_and_player_victims_fall_at_once() {
    let mut scene = Scene {
        local_identity: 42,
        action_delay: Some(delay_table()),
        hero_attacker: Attacker {
            lookface: 1001,
            ..Default::default()
        },
        ..Default::default()
    };
    let at = |x: f32| Some(([x, 10.], 0_u8));
    scene.events.push((
        1,
        Instant::now(),
        sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
            source_position: None,
            actor: 42,
            position: [0, 0],
            skill: 1000,
            level: 0,
            targets: Vec::new(),
            raw: Vec::new(),
        }),
    ));
    // The latest action is a cast: no swing record applies.
    assert_eq!(scene.die_delay(42, at(10.), at(11.)), 200);
    // A later melee hit makes it a swing again.
    scene
        .events
        .push(event_at(2, interaction(42, 400_001, 2, 5)));
    assert_eq!(scene.die_delay(42, at(10.), at(11.)), 300);
    // A kill of a player (id >= 1,000,000) carries no delay at all.
    let mut scene = Scene {
        local_identity: 1_000_042,
        ..Default::default()
    };
    scene
        .events
        .push(event_at(1, interaction(400_001, 1_000_042, 14, 0)));
    scene.intake_deaths([10., 10.], 0, &|_| true);
    assert_eq!(scene.death_actions(1_000_042).delay, 0.);
}
#[test]
fn the_last_damaging_hit_on_a_creature_is_remembered_in_order() {
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    let none = |_: [i32; 2]| true;
    scene
        .events
        .push(event_at(1, interaction(42, 400001, 2, 30)));
    scene
        .events
        .push(event_at(2, interaction(42, 400001, 2, 0)));
    scene
        .events
        .push(event_at(3, interaction(42, 400001, 2, 55)));
    // Hits on the hero, and kinds other than 2, are not creature damage.
    scene
        .events
        .push(event_at(4, interaction(400009, 42, 2, 99)));
    scene
        .events
        .push(event_at(5, interaction(42, 400002, 25, 77)));
    scene.intake_deaths([0., 0.], 0, &none);
    assert_eq!(scene.last_damage.get(&400001), Some(&55));
    assert!(!scene.last_damage.contains_key(&42));
    assert!(!scene.last_damage.contains_key(&400002));
}
#[test]
fn severity_follows_the_native_thresholds_and_exclusions() {
    let t = |damage, life, roll| death_type(450_000, damage, life, false, 0, roll);
    assert_eq!(t(0, 100, 0), 1);
    assert_eq!(t(29, 100, 0), 1);
    // 30..70 percent: a 30% chance of 2.
    assert_eq!((t(30, 100, 29), t(30, 100, 30)), (2, 1));
    assert_eq!((t(69, 100, 0), t(69, 100, 99)), (2, 1));
    // 70..100 percent: a 50% chance of 2.
    assert_eq!((t(70, 100, 49), t(70, 100, 50)), (2, 1));
    assert_eq!((t(99, 100, 0), t(99, 100, 99)), (2, 1));
    // 100..200 -> 2, 200..400 -> 3, 400+ -> 4, whatever the roll.
    assert_eq!((t(100, 100, 99), t(199, 100, 99)), (2, 2));
    assert_eq!((t(200, 100, 0), t(399, 100, 0)), (3, 3));
    assert_eq!((t(400, 100, 0), t(10_000, 100, 0)), (4, 4));
    // Percent uses integer division by the maximum life.
    assert_eq!((t(1, 3, 29), t(1, 3, 99)), (2, 1));
    // A value word of 2 forces 2; flagged or non-creature victims stay plain.
    assert_eq!(death_type(450_000, 0, 100, false, 2, 0), 2);
    assert_eq!(death_type(450_000, 500, 100, true, 0, 0), 1);
    assert_eq!(death_type(450_000, 500, 100, true, 2, 0), 1);
    for victim in [400_000, 500_000, 600_000, 1_000_050] {
        assert_eq!(death_type(victim, 500, 100, false, 2, 0), 1, "{victim}");
    }
    // A zero maximum divides by one, like the native guard.
    assert_eq!(death_type(450_000, 1, 0, false, 0, 0), 2);
    assert_eq!(death_type(450_000, 4, 0, false, 0, 0), 4);
}
#[test]
fn flights_travel_along_the_native_heading_and_stop_before_walls() {
    let open = |_: [i32; 2]| true;
    // Direction 1 (attacker in front) throws the body backwards: facing 0 -> heading 4.
    let p = plan_flight(4, 1, 0, [20, 20], &open).unwrap();
    assert_eq!(p.air, Action::FlightAir(Flight::Back));
    assert_eq!(p.landed, Action::FlightLanded(Flight::Back));
    assert_eq!((p.from, p.to), ([20, 20], [20, 12]));
    // Direction 2 flies along the facing, 3 and 4 sideways.
    assert_eq!(
        plan_flight(2, 2, 6, [20, 20], &open).unwrap().to,
        [24, 20],
        "facing 6 steps +x for four cells"
    );
    assert_eq!(
        plan_flight(2, 3, 0, [20, 20], &open).unwrap().air,
        Action::FlightAir(Flight::Left)
    );
    assert_eq!(
        plan_flight(3, 4, 0, [20, 20], &open).unwrap().air,
        Action::FlightAir(Flight::Right)
    );
    // The kind chooses 4/6/8 cells: kind 3 along facing 6.
    assert_eq!(plan_flight(3, 2, 6, [20, 20], &open).unwrap().to, [26, 20]);
    // A wall at the third cell leaves two cells, and a back-thrown body stopped
    // within half its range (counter <= 4) uses the short clip (370).
    let third = |p: [i32; 2]| p[1] != 17;
    let short = plan_flight(4, 1, 0, [20, 20], &third).unwrap();
    assert_eq!(short.to, [20, 18]);
    assert_eq!(short.air, Action::FlightAir(Flight::Short));
    assert_eq!(short.landed, Action::FlightLanded(Flight::Short));
    // A wall at the sixth cell is beyond half the range: the normal clip, five cells.
    let sixth = |p: [i32; 2]| p[1] != 14;
    let far = plan_flight(4, 1, 0, [20, 20], &sixth).unwrap();
    assert_eq!(far.to, [20, 15]);
    assert_eq!(far.air, Action::FlightAir(Flight::Back));
    // A wall at once leaves the body in place with the short clip.
    let adjacent = |p: [i32; 2]| p[1] != 19;
    let none = plan_flight(4, 1, 0, [20, 20], &adjacent).unwrap();
    assert_eq!(
        (none.to, none.air),
        ([20, 20], Action::FlightAir(Flight::Short))
    );
    // Only the back-thrown clip shortens; sideways and forward keep theirs.
    let side = plan_flight(4, 4, 0, [20, 20], &|p| p[0] != 15).unwrap();
    assert_eq!(side.air, Action::FlightAir(Flight::Right));
    // Ordinary severity and an unknown fall direction have no flight.
    assert!(plan_flight(1, 1, 0, [20, 20], &open).is_none());
    assert!(plan_flight(2, 0, 0, [20, 20], &open).is_none());
    // Map edges stop the body; a path that would leave the coordinate range is dropped.
    let inside = |p: [i32; 2]| p[0] >= 0 && p[1] >= 0;
    assert_eq!(plan_flight(4, 2, 4, [2, 2], &inside).unwrap().to, [2, 0]);
    assert!(plan_flight(4, 2, 4, [2, 2], &open).is_none());
}
#[test]
fn a_thrown_body_slides_over_the_flight_clip_and_then_stays() {
    let plan = FlightPlan {
        air: Action::FlightAir(Flight::Back),
        landed: Action::FlightLanded(Flight::Back),
        from: [20, 20],
        to: [20, 12],
    };
    let mut scene = Scene::default();
    scene.deaths.insert(
        7,
        Death {
            direction: 1,
            flight: Some(plan),
            delay_ms: 200,
        },
    );
    let fall = scene.death_actions(7);
    assert_eq!(fall.air, plan.air);
    assert_eq!(fall.landed, plan.landed);
    assert_eq!(fall.travel, Some(([20., 20.], [20., 12.])));
    // Without a plan nothing travels.
    scene.deaths.insert(
        8,
        Death {
            direction: 3,
            flight: None,
            delay_ms: 200,
        },
    );
    assert_eq!(scene.death_actions(8).travel, None);
}
fn hit_event(sequence: u64, target: u32, value: u32) -> (u64, Instant, sandbox_net::combat::Event) {
    (
        sequence,
        Instant::now(),
        sandbox_net::combat::Event::Interaction(sandbox_net::combat::Interaction {
            timestamp: 0,
            actor: 9,
            target,
            position: [0, 0],
            kind: 2,
            value,
            extra: 0,
            raw: Vec::new(),
        }),
    )
}
#[test]
fn a_hit_received_mid_step_is_dropped_for_good() {
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    // Received while the hero is stepping: never shown, even once the step ends.
    scene.events.push(hit_event(1, 42, 10));
    scene.intake_with(|_| Action::RunRight);
    assert!(scene.suppressed.contains(&1));
    scene.intake_with(|_| Action::Idle);
    assert!(
        scene.suppressed.contains(&1),
        "later idle must not revive it"
    );
    // Received while idle: shown.
    scene.events.push(hit_event(2, 42, 10));
    scene.intake_with(|_| Action::Idle);
    assert!(!scene.suppressed.contains(&2));
    // Hits on other targets are not evaluated against the hero.
    scene.events.push(hit_event(3, 7, 10));
    scene.intake_with(|_| Action::Jump);
    assert!(!scene.suppressed.contains(&3));
}
#[test]
fn a_hit_received_during_a_hit_or_swing_is_dropped_and_sequence_reset_recovers() {
    let mut scene = Scene {
        local_identity: 42,
        ..Default::default()
    };
    scene.events.push(hit_event(5, 42, 0));
    scene.intake_with(|_| Action::Attack);
    assert!(scene.suppressed.contains(&5));
    scene.events.push(hit_event(6, 42, 3));
    scene.intake_with(|_| Action::Hit);
    assert!(scene.suppressed.contains(&6));
    // A new session restarts sequence numbers; old suppressions are discarded.
    scene.events = vec![hit_event(1, 42, 3)];
    scene.intake_with(|_| Action::Idle);
    assert!(scene.suppressed.is_empty());
}
#[test]
fn persistent_effect_keeps_its_clock_until_received_status_clears() {
    let mut scene = Scene {
        status_catalog: Some(std::sync::Arc::new(
            sandbox_data::status_effect::Catalog::parse(
                b"00800000 Tornado NULL\n00040000 SuperSoldier NULL\n",
            )
            .unwrap(),
        )),
        ..Default::default()
    };
    scene.sync_status(42, 0x800000);
    let started = scene.visuals()[0].started;
    scene.sync_status(42, 0x800000 | 0x40);
    let visual = &scene.visuals()[0];
    assert_eq!(visual.started, started);
    assert_eq!(visual.name, "Tornado");
    assert!(visual.looping);
    assert!(visual.fixed_position.is_none());
    assert_eq!(visual.rotation, 0.);
    scene.sync_status(42, 0);
    assert!(scene.visuals().is_empty());
    scene.sync_status(43, 0x40000);
    assert_eq!(scene.visuals()[0].actor, 43);
}
#[test]
fn monster_kill_launches_rising_and_homing_soul_then_green_glow() {
    let now = Instant::now();
    let mut scene = Scene {
        local_identity: 1_000_001,
        ..Default::default()
    };
    let monster = Actor::new(
        sandbox_net::actors::Spawn {
            identity: 400_123,
            lookface: 1,
            flags: 0,
            guild: 0,
            rank: 0,
            equipment: [0; 5],
            colors: [0; 3],
            position: [440, 450],
            hair: 0,
            facing: 0,
            action: 100,
            health: 10,
            level: 1,
            names: vec!["Pheasant".into()],
            raw: Vec::new(),
        },
        now,
    );
    scene.records.insert(400_123, monster);
    let mut kill = sandbox_net::combat::Interaction::decode(
        &sandbox_net::combat::attack(1_000_001, 400_123, [440, 450]).unwrap(),
    )
    .unwrap();
    kill.kind = 14;
    scene
        .events
        .push((1, now, sandbox_net::combat::Event::Interaction(kill)));
    scene.intake_deaths([442.0, 452.0], 0, &|_| true);
    let rising = scene.soul_visuals([442.0, 452.0], now + std::time::Duration::from_millis(750));
    assert_eq!(rising.len(), 1);
    assert_eq!(rising[0].name, SOUL_EFFECT);
    assert_eq!(rising[0].fixed_position, Some([440.0, 450.0]));
    assert!((rising[0].offset[1] + 50.0).abs() < 1.0);
    assert_eq!(rising[0].trail.len(), 13);
    assert_eq!(rising[0].trail[0], rising[0].offset);
    assert!(rising[0].trail[12][1] > rising[0].trail[0][1]);
    assert_eq!(
        rising[0].trail_texture.as_deref(),
        Some("c3/effect/soul/1.dds")
    );
    let flying = scene.soul_visuals([442.0, 452.0], now + std::time::Duration::from_millis(1650));
    assert_eq!(flying.len(), 1);
    assert_eq!(flying[0].name, SOUL_EFFECT);
    assert!(flying[0].offset[1] > -100.0);
    assert_eq!(flying[0].trail.len(), 13);
    assert!(flying[0].trail[0] != flying[0].trail[12]);
    let arrived = scene.soul_visuals([442.0, 452.0], now + std::time::Duration::from_millis(2400));
    assert_eq!(arrived.len(), 1);
    assert_eq!(arrived[0].name, SOUL_ARRIVAL_EFFECT);
    assert_eq!(arrived[0].actor, 1_000_001);
    assert!(!arrived[0].looping);
}
