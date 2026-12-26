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
    assert!(scene.spell_sounds(&spell(1161)).is_empty());
    let rapid = scene.spell_numbers((0, Instant::now()), &spell(8000));
    assert_eq!(rapid.len(), 5);
    assert_eq!(rapid[0].2, 0.8);
    let mut cast = spell(8000);
    cast.source_position = Some([1, 0]);
    cast.position = [0, 1];
    cast.targets[0].1 = 7;
    let key = (0, Instant::now());
    let mut shown = Vec::new();
    // A 45 px flight plus the 300 ms digit delay puts onset at 1.128125 s.
    scene.visible_numbers(key, &cast, 1.128, &mut shown);
    assert!(shown.is_empty());
    scene.visible_numbers(key, &cast, 1.129, &mut shown);
    assert_eq!(shown.len(), 1);
    shown.clear();
    scene.visible_numbers(key, &cast, 1.73, &mut shown);
    assert_eq!(
        shown.iter().map(|n| (n.0, n.1, n.3)).collect::<Vec<_>>(),
        [
            (7, 1, Some(0)),
            (7, 1, Some(1)),
            (7, 1, Some(2)),
            (7, 1, Some(3)),
            (7, 3, Some(4))
        ]
    );
    assert!(rapid.iter().all(|n| n.0 == 7));
    scene.events.push((
        1,
        Instant::now(),
        sandbox_net::combat::Event::Spell(spell(8000)),
    ));
    let sounds = scene.spell_sounds(&spell(8000));
    let impacts = scene.visuals();
    assert!(sounds.is_empty());
    assert_eq!(impacts.len(), 5);
    for (i, (id, _, time)) in rapid.iter().enumerate() {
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
        swing: Default::default(),
        server_swing: false,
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
fn player_kill_keeps_the_same_clip_and_heading_on_both_clients() {
    let victim = 1_000_001_u32;
    let killer = 1_000_002_u32;
    let actor = |id: u32, position: [u16; 2], facing: u8| {
        let mut raw = [0_u8; 92];
        raw[..4].copy_from_slice(&[92, 0, 246, 3]);
        raw[4..8].copy_from_slice(&id.to_le_bytes());
        raw[8..12].copy_from_slice(&1003_u32.to_le_bytes());
        raw[52..54].copy_from_slice(&position[0].to_le_bytes());
        raw[54..56].copy_from_slice(&position[1].to_le_bytes());
        raw[58] = facing;
        Actor::new(
            sandbox_net::actors::Spawn::decode(&raw).unwrap(),
            Instant::now(),
        )
    };
    let mut local = Scene::default();
    local.sync_status(victim, 0x20);
    local.replace(vec![actor(killer, [51, 63], 1)]);
    let mut observer = Scene::default();
    observer.sync_status(killer, 0);
    observer.replace(vec![actor(victim, [50, 64], 5)]);
    let kill = event_at(1, interaction(killer, victim, 14, 0));
    local.events.push(kill.clone());
    observer.events.push(kill);
    local.intake_deaths([50., 64.], 5, &|_| true);
    observer.intake_deaths([51., 63.], 1, &|_| true);
    assert_eq!(local.death_actions(victim), observer.death_actions(victim));
    assert_eq!(local.death_actions(victim).landed, Action::Corpse);
    let heading = -6. * std::f32::consts::FRAC_PI_4;
    assert_eq!(local.death_facing(victim, 0.), heading);
    assert_eq!(observer.death_facing(victim, 1.), heading);
    local.sync_status(victim, 0);
    assert_eq!(local.death_facing(victim, 1.), 1.);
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
                facing: None,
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
        entry(11_000_402, 410),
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
    let mut second = interaction(42, 400_001, 2, 5);
    second.swing = sandbox_net::combat::Swing::Second;
    scene.events.push(event_at(3, second));
    assert_eq!(scene.die_delay(42, at(10.), at(11.)), 410);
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
#[test]
fn rapid_profiles_prioritize_exact_gear_and_ignore_invalid_rows() {
    let profiles=FlyingObjects::parse(b"[999999.1050001]\nSimpleObjID=10001\nEffectIndex=NULL\nTargetEffect=NULL\n[500009.999999]\nSimpleObjID=10001\nEffectIndex=generic\n[500009.1050001]\nSimpleObjID=10001\nEffectIndex=exact\n[bad.1050001]\nSimpleObjID=10001\n[500019.1050001]\nSimpleObjID=2\nEffectIndex=invalid\n");
    assert_eq!(profiles.0.len(), 3);
    assert_eq!(
        profiles
            .lookup(500009, 1050001)
            .unwrap()
            .attachment
            .as_deref(),
        Some("exact")
    );
    assert_eq!(
        profiles
            .lookup(500009, 1050002)
            .unwrap()
            .attachment
            .as_deref(),
        Some("generic")
    );
    assert!(
        profiles
            .lookup(500019, 1050001)
            .unwrap()
            .attachment
            .is_none()
    );
    assert!(profiles.lookup(500019, 0).is_none());
}

#[test]
fn supplied_bow_grades_and_ammunition_select_the_recorded_trails() {
    let Some(mut assets) = Assets::test_installation() else {
        return;
    };
    let profiles = FlyingObjects::parse(&assets.read("ini/3DFlyingObj.ini").unwrap());
    let check = |bow, ammo, trail: Option<&str>, hit: Option<&str>| {
        let row = profiles.lookup(bow, ammo).unwrap();
        assert_eq!(row.attachment.as_deref(), trail, "{bow}.{ammo}");
        assert_eq!(row.target.as_deref(), hit, "{bow}.{ammo}");
    };
    for bow in (500009..=500329).step_by(10) {
        let art = match bow {
            500139 => 500129,
            500189 => 500179,
            500229..=500269 => 500229,
            500279..=500319 => 500279,
            _ => bow,
        };
        let trail = format!("arrow{art}");
        for ammo in 1050000..=1050002 {
            let hit = (ammo == 1050002).then_some("hitstar");
            check(bow, ammo, Some(&trail), hit);
            for grade in 3..=8 {
                check(bow - 9 + grade, ammo, None, hit);
            }
        }
    }
    // The recorded Super AncientBow and Unique HornBow share special ammunition art.
    for bow in [500209, 500077] {
        for (range, trail, hit) in [
            (1050020..=1050023, "arrow-l1", "levin-9"),
            (1050030..=1050033, "arrow-f1", "body"),
            (1050040..=1050043, "arrow-p1", "hit-p"),
            (1050050..=1050052, "arrow-i1", "body-9"),
        ] {
            for ammo in range {
                check(bow, ammo, Some(trail), Some(hit));
            }
        }
        assert!(profiles.lookup(bow, 1050053).is_none());
    }
}

#[test]
fn rapid_fire_levels_launch_two_through_seven_arrows_with_matching_damage() {
    let flight = ArrowFlight::between([10., 10.], [15., 5.]).unwrap();
    let start = Instant::now();
    for level in 0..=5 {
        let hits = volley(117, level);
        assert_eq!(hits.len(), level as usize + 2);
        assert_eq!(hits.iter().map(|h| h.1).sum::<u32>(), 117);
        for (index, (offset, _)) in hits.iter().enumerate() {
            let launch = 0.8 + index as f32 * 0.15;
            assert!((launch - ArrowFlight::LAUNCH - offset).abs() < 1e-5);
            let mut visuals = Vec::new();
            flight.append(
                &mut visuals,
                1,
                start,
                volley_count(level),
                launch + 0.01,
                Some("arrow500209"),
            );
            for name in ["@rapid-arrow", "arrow500209"] {
                let launched = visuals
                    .iter()
                    .filter(|v| v.visible && v.name == name && (v.delay - launch).abs() < 1e-5);
                assert_eq!(launched.count(), 1);
            }
        }
    }
}

#[test]
fn rapid_profiles_follow_the_casters_equipment_and_expire_with_the_cast() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/3DFlyingObj.ini").is_file() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let profiles = FlyingObjects::parse(&assets.read("ini/3DFlyingObj.ini").unwrap());
    assert_eq!(profiles.0.len(), 117);
    assert_eq!(
        profiles
            .lookup(500239, 1050001)
            .unwrap()
            .attachment
            .as_deref(),
        Some("arrow500229")
    );
    assert_eq!(
        profiles
            .lookup(500239, 1050020)
            .unwrap()
            .attachment
            .as_deref(),
        Some("arrow-l1")
    );
    let mut scene = Scene {
        local_identity: 1_000_001,
        flying_objects: profiles.into(),
        magic: Some(
            sandbox_data::magic::Catalog::parse(&assets.read("ini/MagicType.dat").unwrap())
                .unwrap()
                .into(),
        ),
        ..Default::default()
    };
    let now = Instant::now();
    let spell = |actor| {
        sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
            actor,
            source_position: Some([10, 10]),
            position: [15, 5],
            skill: 8000,
            level: 2,
            targets: vec![(42, 7, 0)],
            raw: Vec::new(),
        })
    };
    scene.hero_attacker.right = 500239;
    scene.hero_attacker.left = 1050001;
    // Ten lift ticks at cast time, then land during the 800 ms windup.
    scene.local_lift = Lift::update(
        None,
        0x0800_0000,
        now - std::time::Duration::from_millis(330),
    );
    scene.events.push((1, now, spell(scene.local_identity)));
    scene.steer([10., 10.], now);
    scene.local_lift = None;
    scene.hero_attacker.right = 500003;
    scene.steer([10., 10.], now);
    let visuals = scene.visuals();
    let model = visuals.iter().find(|v| v.name == "@rapid-arrow").unwrap();
    let trail = visuals.iter().find(|v| v.name == "arrow500229").unwrap();
    assert_eq!(model.offset, [25., -124.]);
    let sandbox_net::combat::Event::Spell(packet) = &scene.events[0].2 else {
        unreachable!()
    };
    // Landing during windup must not shorten the damage or hit-effect clock.
    assert_eq!(scene.rapid_delay((1, now), packet), 0.8 + 301. / 1600.);
    assert_eq!(model.scale, 0.65);
    assert_eq!(trail.scale, model.scale);
    assert_eq!(
        (model.delay, model.offset, model.rotation, model.visible),
        (trail.delay, trail.offset, trail.rotation, trail.visible)
    );
    assert!(!visuals.iter().any(|v| v.name == "hitstar"));
    let mut raw = [0u8; 92];
    raw[..4].copy_from_slice(&[92, 0, 246, 3]);
    raw[4..8].copy_from_slice(&1_000_002u32.to_le_bytes());
    raw[8..12].copy_from_slice(&11003u32.to_le_bytes());
    let mut remote = Actor::new(sandbox_net::actors::Spawn::decode(&raw).unwrap(), now);
    remote.spawn.equipment[3] = 500329;
    remote.spawn.equipment[4] = 1050002;
    scene.replace(vec![remote]);
    scene.events = vec![(2, now, spell(1_000_002))];
    scene.steer([10., 10.], now);
    assert_eq!(scene.bow_casts.len(), 1);
    let visuals = scene.visuals();
    assert!(visuals.iter().any(|v| v.name == "arrow500329"));
    assert_eq!(visuals.iter().filter(|v| v.name == "hitstar").count(), 4);
    scene.events.clear();
    scene.steer([10., 10.], now);
    assert!(scene.bow_casts.is_empty());
}

#[test]
fn bow_origin_uses_signed_integer_offsets_before_lift() {
    for (target, expected) in [
        ([51., 64.], [22., -160.]),
        ([43., 64.], [-22., -181.]),
        ([51., 68.], [0., -147.]),
    ] {
        let flight = ArrowFlight::between([47., 64.], target)
            .unwrap()
            .with_height(100.);
        let mut arrows = Vec::new();
        flight.append(&mut arrows, 1, Instant::now(), 1, ArrowFlight::LAUNCH, None);
        assert_eq!(arrows[0].offset, expected);
    }
}

#[test]
fn arrow_arrival_uses_the_distance_from_the_lifted_origin() {
    let flight = ArrowFlight::between([10., 10.], [15., 5.]).unwrap();
    assert_eq!(flight.impact(), 0.8 + 295. / 1600.);
    let flight = flight.with_height(100.);
    let impact = flight.impact();
    // (25, -164) to (320, -60) spans 312 whole pixels.
    assert_eq!(impact, 0.8 + 312. / 1600.);
    let mut arrows = Vec::new();
    let middle = (ArrowFlight::LAUNCH + impact) * 0.5;
    flight.append(&mut arrows, 1, Instant::now(), 1, middle, Some("trail"));
    assert_eq!(arrows.len(), 2);
    assert_eq!(arrows[0].offset, arrows[1].offset);
    let [x, y] = arrows[1].offset;
    assert!((x - 172.5).abs() < 0.001);
    assert!((y + 112.).abs() < 0.001);
    assert!((-160. ..-60.).contains(&y));
}

#[test]
fn diagonal_arrow_travel_matches_two_original_frame_intervals() {
    // ArcherTest at 74.100 s, 30 fps. Compare net tip displacement because
    // the two individual recorded frame steps are uneven. The exact target
    // tile isn't known, so use a down-left path long enough for both samples.
    let recorded = (166_f32 - 114.).hypot(268. - 173.);
    let flight = ArrowFlight::between([47., 64.], [52., 73.]).unwrap();
    let start = Instant::now();
    let sample = |age| {
        let mut visuals = Vec::new();
        flight.append(&mut visuals, 1, start, 1, age, Some("arrow500209"));
        assert_eq!(visuals.len(), 2);
        assert!(visuals.iter().all(|v| v.visible));
        assert_eq!(visuals[0].offset, visuals[1].offset);
        visuals[0].offset
    };
    let [x, y] = sample(0.82);
    let [end_x, end_y] = sample(0.82 + 2. / 30.);
    assert!(end_x < x && end_y > y);
    assert!(((end_x - x).hypot(end_y - y) - recorded).abs() < 4.);
}

#[test]
fn rapid_arrows_preload_fly_and_expire_at_each_impact() {
    let mut p = sandbox_net::combat::SpellEffect {
        actor: 1,
        source_position: Some([10, 10]),
        position: [15, 5],
        skill: 8000,
        level: 2,
        targets: vec![(2, 7, 0)],
        raw: Vec::new(),
    };
    let flight = ArrowFlight::new(&p).unwrap();
    let start = Instant::now();
    let sample = |age| {
        let mut arrows = Vec::new();
        flight.append(&mut arrows, 1, start, 4, age, None);
        arrows
    };
    let pending = sample(0.);
    assert_eq!(pending.len(), 1);
    assert!(!pending[0].visible);
    let launched = sample(0.8);
    assert_eq!(launched[0].scale, 0.65);
    assert_eq!(launched[0].offset, [25., -64.]);
    assert!(launched[0].visible);
    assert_eq!(launched[0].fixed_position, Some([10., 10.]));
    let overlap = sample(0.96);
    assert_eq!(overlap.iter().filter(|v| v.visible).count(), 2);
    assert!((overlap[0].offset[0] - 281.).abs() < 0.001);
    assert!((overlap[1].offset[0] - 41.).abs() < 0.001);
    assert_eq!(sample(flight.impact())[0].delay, 0.8 + 0.15);
    assert!(sample(1.44).is_empty());
    p.position = [10, 10];
    assert!(ArrowFlight::new(&p).is_none());
    p.source_position = None;
    assert!(ArrowFlight::new(&p).is_none());
}

#[test]
fn supplied_rapid_arrow_draws_along_the_flight_heading() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/3DFlyingObj.ini").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let profiles =
        sandbox_data::ini::SectionCatalog::parse(&assets.read("ini/3DFlyingObj.ini").unwrap());
    assert!(!profiles.sections().is_empty());
    assert!(
        profiles
            .sections()
            .iter()
            .all(|s| s.first("SimpleObjID") == Some("10001"))
    );
    let catalog = crate::weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures =
        sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3dtexture.ini").unwrap());
    let effect = crate::character::CoolEffect::load(
        &mut assets,
        &catalog,
        &textures,
        crate::character::CoolEffect::RAPID_ARROW.into(),
    )
    .unwrap();
    assets.image(&effect.parts[0].texture).unwrap();
    let flight = ArrowFlight::between([1., 6.], [6., 1.]).unwrap();
    let mut arrows = Vec::new();
    flight.append(&mut arrows, 1, Instant::now(), 1, 0.8, None);
    let batches = crate::world_effects::Model::sample_oriented(
        &effect.parts,
        &effect.particles,
        0.,
        true,
        arrows[0].rotation,
    );
    let vertices = &batches[0].vertices;
    assert!(vertices.iter().any(|(p, _, a)| p[0] < -50. && *a > 0.));
    assert!(vertices.iter().any(|(p, _, a)| p[0] > 5. && *a > 0.));
    assert!(vertices.iter().all(|(p, _, _)| p[1].abs() < 20.));
}
#[test]
fn line_skills_draw_full_size_along_the_attack_in_all_eight_directions() {
    let mut scene = Scene::default();
    let mut catalog = sandbox_data::magic::Catalog {
        records: Default::default(),
    };
    // Sort 14 is the line skills; sort 4 is another directional sequence.
    for (identity, sort) in [(1045_u16, 14_u32), (9000, 4)] {
        let mut raw = vec![0_u8; 1584];
        raw[4..8].copy_from_slice(&sort.to_le_bytes());
        raw[140..144].copy_from_slice(&3_u32.to_le_bytes());
        raw[1120..1123].copy_from_slice(b"hit");
        raw[1444..1449].copy_from_slice(b"a.tme");
        catalog.records.insert(
            (u32::from(identity), 0),
            sandbox_data::magic::Definition {
                identity: u32::from(identity),
                level: 0,
                name: "Synthetic".into(),
                raw,
            },
        );
    }
    scene.magic = Some(std::sync::Arc::new(catalog));
    let mut bytes = 1_u32.to_le_bytes().to_vec();
    bytes.resize(4 + 144, 0);
    bytes[4..7].copy_from_slice(b"gas");
    // Authored X 64, so the row sits two quantized steps along the attack.
    bytes[4 + 136..4 + 140].copy_from_slice(&64_i32.to_le_bytes());
    scene.terrain.insert(
        "a.tme".into(),
        sandbox_data::terrain_magic::Sequence::parse(&bytes).unwrap(),
    );
    for skill in [1045, 9000] {
        for delta in [
            [0_i16, 8],
            [-8, 8],
            [-8, 0],
            [-8, -8],
            [0, -8],
            [8, -8],
            [8, 0],
            [8, 8],
        ] {
            scene.events = vec![(
                1,
                Instant::now(),
                sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
                    source_position: Some([100, 100]),
                    actor: 1,
                    position: [(100 + delta[0]) as u16, (100 + delta[1]) as u16],
                    skill,
                    level: 0,
                    targets: vec![(7, 5, 0)],
                    raw: Vec::new(),
                }),
            )];
            let visuals = scene.visuals();
            assert_eq!(visuals.len(), 2);
            assert!(visuals.iter().all(|v| v.scale == 1.));
            let gas = visuals.iter().find(|v| v.name == "gas").unwrap();
            assert_eq!(gas.fixed_position, Some([100., 100.]));
            let screen = [
                f32::from(delta[0] - delta[1]),
                f32::from(delta[0] + delta[1]),
            ];
            // The model's forward (+X) axis and the row offset both point at the target.
            let forward = [
                gas.rotation.cos(),
                -gas.rotation.sin() * std::f32::consts::FRAC_1_SQRT_2,
            ];
            for axis in 0..2 {
                for along in [forward[axis], gas.offset[axis]] {
                    if screen[axis] == 0. {
                        assert!(along.abs() < 0.02, "{delta:?} {along}");
                    } else {
                        assert!(along * screen[axis] > 0., "{delta:?} {along}");
                    }
                }
            }
        }
    }
}

#[test]
fn each_level_of_the_line_skills_plays_its_own_longer_sequence() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/MagicType.dat").exists() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let catalog = std::sync::Arc::new(
        sandbox_data::magic::Catalog::parse(&assets.read("ini/MagicType.dat").unwrap()).unwrap(),
    );
    let effects = crate::weapon_effects::Catalog::load(&mut assets).unwrap();
    let textures =
        sandbox_data::ini::IdPathCatalog::parse(&assets.read("ini/3DTexture.ini").unwrap());
    // Fast Blade and Scent Sword, levels 0 to 4.
    // Per level: sequence rows and the farthest one. The distance in tiles the
    // skill hits (record+64) is 4 to 8, and the sequences reach in step with it.
    for (skill, rows, reach) in [
        (1045_u16, [6, 8, 10, 11, 13], [210., 270., 330., 380., 444.]),
        (1046, [6, 11, 15, 17, 20], [210., 270., 330., 390., 450.]),
    ] {
        for ((level, rows), (distance, reach)) in (0_u16..).zip(rows).zip((4_u32..).zip(reach)) {
            let definition = &catalog.records[&(u32::from(skill), u32::from(level))];
            let file = definition.asset(1444).unwrap();
            let sequence = sandbox_data::terrain_magic::Sequence::parse(
                &assets.read(&format!("ini/tme/{file}")).unwrap(),
            )
            .unwrap();
            assert_eq!(sequence.entries.len(), rows, "{skill} L{level}");
            assert_eq!(definition.number(64), distance, "{skill} L{level}");
            let farthest = sequence
                .entries
                .iter()
                .map(|e| e.offset[0].abs())
                .fold(0., f32::max);
            assert_eq!(farthest, reach, "{skill} L{level}");
            let mut scene = Scene {
                magic: Some(catalog.clone()),
                ..Default::default()
            };
            scene.terrain.insert(file, sequence);
            scene.events = vec![(
                1,
                Instant::now(),
                sandbox_net::combat::Event::Spell(sandbox_net::combat::SpellEffect {
                    source_position: Some([100, 100]),
                    actor: 1,
                    position: [108, 100],
                    skill,
                    level,
                    targets: vec![(7, 5, 0)],
                    raw: Vec::new(),
                }),
            )];
            let visuals = scene.visuals();
            // The sequence rows plus the hit on the one target.
            assert_eq!(visuals.len(), rows + 1, "{skill} L{level}");
            assert!(visuals.iter().all(|v| v.scale == 1.));
            for visual in &visuals {
                crate::character::CoolEffect::load(
                    &mut assets,
                    &effects,
                    &textures,
                    visual.name.clone(),
                )
                .unwrap_or_else(|e| panic!("{skill} L{level} {}: {e}", visual.name));
            }
        }
    }
}
