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
    // Role damage follows the reaction clock. RapidFire splits the total.
    let mut scene = Scene::default();
    let mut catalog = sandbox_data::magic::Catalog {
        records: Default::default(),
    };
    let mut fire = record(1, 0, 800);
    fire.raw[1120..1127].copy_from_slice(b"hitstar");
    fire.raw[1184..1187].copy_from_slice(b"bow");
    catalog.records.insert((8000, 3), fire);
    let mut role = record(1, 0, 903);
    role.raw[1116..1120].copy_from_slice(&120u32.to_le_bytes());
    role.raw[1580..1584].copy_from_slice(&130u32.to_le_bytes());
    role.raw[1184..1187].copy_from_slice(b"hit");
    catalog.records.insert((1000, 3), role);
    catalog.records.insert((1150, 3), record(2, 0, 903));
    let mut missile = record(2, 0, 903);
    missile.raw[1508..1512].copy_from_slice(b"bolt");
    missile.raw[1184..1187].copy_from_slice(b"hit");
    catalog.records.insert((1160, 3), missile);
    let mut split = record(2, 0, 800);
    split.raw[1508..1512].copy_from_slice(b"bolt");
    split.raw[856..860].copy_from_slice(b"cast");
    split.raw[1184..1187].copy_from_slice(b"hit");
    catalog.records.insert((1161, 3), split);
    catalog.records.insert((1230, 3), record(0, 0, 903));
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
    let role = spell(1000);
    assert_eq!(
        scene.spell_numbers((0, Instant::now()), &role),
        vec![(7, 100, 0.25), (8, 40, 0.25)]
    );
    let hit = ("hit".into(), 0.25, Some(0.));
    assert_eq!(scene.spell_sounds(&role), vec![hit]);
    let mut bolt = spell(1160);
    bolt.source_position = Some([8, 2]);
    let delay = scene.spell_numbers((0, Instant::now()), &bolt)[0].2;
    assert!(delay > 0.);
    assert_eq!(
        scene.spell_sounds(&bolt),
        vec![("hit".into(), delay, Some(0.))]
    );
    assert!(
        scene
            .spell_numbers((0, Instant::now()), &spell(1230))
            .is_empty()
    );
    let split = scene.spell_sounds(&spell(1161));
    assert_eq!(split[0], ("cast".into(), 0., None));
    assert_eq!(split[1].2, Some(0.));
    assert_eq!(split[2].2, Some(0.15));
    let rapid = scene.spell_numbers((0, Instant::now()), &spell(8000));
    assert_eq!(rapid.len(), 5);
    assert!(rapid.iter().all(|n| n.0 == 7));
    scene.events.push((
        1,
        Instant::now(),
        sandbox_net::combat::Event::Spell(spell(8000)),
    ));
    let sounds = scene.spell_sounds(&spell(8000));
    let impacts = scene.visuals();
    assert_eq!(sounds.len(), 5);
    assert_eq!(impacts.len(), 5);
    for (i, (id, _, time)) in rapid.iter().enumerate() {
        assert_eq!(sounds[i], ("bow".to_string(), *time, Some(i as f32 * 0.15)));
        assert_eq!(impacts[i].actor, *id);
        assert_eq!(impacts[i].delay, *time);
    }
    assert_eq!(
        scene.spell_numbers((0, Instant::now()), &spell(1150)),
        vec![(7, 100, 0.), (8, 40, 0.)]
    );
    // Unknown skills fall back to the plain list.
    assert_eq!(scene.spell_numbers((0, Instant::now()), &spell(9)).len(), 2);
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
            .projectile_visuals(0, &spell, now, &definition(1))
            .is_empty()
    );
    let flying = scene.projectile_visuals(0, &spell, now, &definition(2));
    assert_eq!(flying.len(), 1);
    let visual = &flying[0];
    assert_eq!(visual.name, "huojian");
    assert!(visual.looping && visual.visible);
    assert_eq!(visual.fixed_position, Some([10., 10.]));
    // At launch the missile sits 50 px above the caster's ground point.
    assert!(visual.offset[1] < 0. && visual.offset[1] >= -50.);
    // Well after arrival it is hidden but still reported so its asset loads.
    let landed = scene.projectile_visuals(
        0,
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
            .projectile_visuals(0, &unknown, now, &definition(2))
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
fn revival_discards_the_previous_fall_even_with_a_late_kill_batch() {
    let mut scene = Scene::default();
    scene.sync_status(1_000_001, 0x20);
    let start = scene.life.fallen.unwrap();
    let kill = interaction(400001, 1_000_001, 14, 0);
    scene.events = vec![event_at(1, kill.clone())];
    scene.intake_deaths([10., 10.], 0, &|_| true);
    assert_eq!(scene.life.fallen, Some(start));
    assert!(scene.deaths.contains_key(&1_000_001));
    let late = event_at(2, kill);
    scene.sync_status(1_000_001, 0x420);
    scene.sync_status(1_000_001, 0);
    scene.events.push(late);
    scene.intake_deaths([10., 10.], 0, &|_| true);
    assert!(scene.life.fallen.is_none());
    assert!(!scene.deaths.contains_key(&1_000_001));
    scene.sync_status(1_000_001, 0x20);
    assert_eq!(scene.death_actions(1_000_001).air, Action::Dead);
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
#[path = "actors/effects.rs"]
mod effects;
#[path = "actors/knockback.rs"]
mod knockback;
