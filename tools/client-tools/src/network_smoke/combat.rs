use super::*;
/// Explicitly mutates only the separately prepared actor/combat fixture.
pub fn combat_probe(args: &[OsString]) -> Result<()> {
    let (root, output) = paths(args)?;
    if !root
        .join("private-validation/server-lab/actors-combat-01/PREPARED.json")
        .is_file()
    {
        return Err("Prepare the separate actors-combat-01 fixture first".into());
    }
    let session = Session::start(
        root.join("assets/5065/Conquer.exe"),
        Login::new(
            "127.0.0.1:49958".parse()?,
            Some("127.0.0.1:45816".parse()?),
            "Lab5065",
            "admin",
            "admin",
        )?,
    )?;
    let deadline = Instant::now() + Duration::from_secs(25);
    let mut world = None;
    while Instant::now() < deadline {
        match session.events.recv_timeout(Duration::from_millis(100)) {
            Ok(Event::World(w)) => {
                world = Some(w);
                break;
            }
            Ok(Event::Failed(error)) => return Err(error.into()),
            _ => {}
        }
    }
    let world = world.ok_or("Combat fixture failed to enter world")?;
    if world.location.map != 1002 {
        return Err("Combat fixture must start in Twin City".into());
    }
    if world.character.identity != 4983955 || world.character.name != "Test[PM]" {
        return Err("Unexpected disposable combat fixture character; no combat submitted".into());
    }
    session.world_ready();
    let equipment = session.status(None).ok_or("Missing fixture inventory")?;
    let main = equipment
        .items
        .iter()
        .find(|i| i.slot == 4)
        .ok_or("Fixture main weapon missing")?;
    let original_off = equipment
        .items
        .iter()
        .find(|i| i.slot == 5)
        .cloned()
        .ok_or("Fixture off weapon missing")?;
    let spare = equipment
        .items
        .iter()
        .find(|i| i.slot == 0 && i.kind / 1000 == main.kind / 1000)
        .cloned()
        .ok_or("Fixture needs an existing matching spare weapon")?;
    fixture_item_request(&session, original_off.identity, 6, 5)?;
    wait_fixture_slot(&session, original_off.identity, 0)?;
    fixture_item_request(&session, spare.identity, 4, 5)?;
    wait_fixture_slot(&session, spare.identity, 5)?;
    let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
    let map = crate::map::Map::load(&mut assets, 1002)?;
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut sent = 0;
    let mut spell_sent = false;
    let mut attack_sent = false;
    let mut target = 0;
    let mut spell = false;
    let mut melee = false;
    let mut killed = false;
    let mut spell_attempts = 0;
    let mut next_spell = Instant::now();
    let mut attack_after = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if let Ok(Event::Failed(error)) = session.events.try_recv() {
            return Err(error.into());
        }
        let state = session
            .movement()
            .ok_or("Missing combat fixture movement")?;
        let entities = session.npcs(None).ok_or("Missing actor fixture state")?;
        for (_, _, event) in &entities.events {
            match event {
                sandbox_net::combat::Event::Spell(p)
                    if p.actor == world.character.identity && p.skill == 1115 =>
                {
                    spell = true
                }
                sandbox_net::combat::Event::Interaction(p)
                    if p.actor == world.character.identity && [2, 14, 25].contains(&p.kind) =>
                {
                    melee = true;
                    killed |= p.kind == 14;
                }
                _ => {}
            }
        }
        if spell && melee {
            break;
        }
        if state.step.is_some() {
            thread::sleep(Duration::from_millis(20));
            continue;
        }
        let from = state.destination();
        let candidate = entities
            .actors
            .iter()
            .filter(|a| {
                a.spawn.name() == "Pheasant"
                    && a.attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(a.spawn.health))
                        > 0
            })
            .min_by_key(|a| {
                a.position[0]
                    .abs_diff(from[0])
                    .max(a.position[1].abs_diff(from[1]))
            });
        let Some(actor) = candidate else {
            thread::sleep(Duration::from_millis(50));
            continue;
        };
        let to = actor.position;
        let distance = to[0].abs_diff(from[0]).max(to[1].abs_diff(from[1]));
        if distance > 1 {
            if sent >= 48 {
                return Err("Combat fixture walk budget exceeded".into());
            }
            let mut cells: Vec<_> = sandbox_net::movement::DIRECTIONS
                .into_iter()
                .filter_map(|d| {
                    let p = [i32::from(from[0]) + d[0], i32::from(from[1]) + d[1]];
                    if !map.walkable(p) {
                        return None;
                    }
                    Some([u16::try_from(p[0]).ok()?, u16::try_from(p[1]).ok()?])
                })
                .filter(|p| p[0].abs_diff(to[0]).max(p[1].abs_diff(to[1])) < distance)
                .collect();
            cells.sort_by_key(|p| p[0].abs_diff(to[0]).max(p[1].abs_diff(to[1])));
            let cell = *cells
                .first()
                .ok_or("Fixture target needs a full path; no safe adjacent step")?;
            if session.plan(sandbox_net::movement::Plan::Route {
                epoch: state.epoch,
                from,
                cells: vec![cell],
                running: true,
                durations: [Duration::from_millis(250).into(); 4],
            })? {
                sent += 1;
            }
        } else if !spell && spell_attempts < 3 && Instant::now() >= next_spell {
            // Native ground path 0x4c48e8 uses target zero and clicked coordinates.
            session.cast(1115, 0, to, std::time::Duration::ZERO, Default::default())?;
            spell_sent = true;
            spell_attempts += 1;
            next_spell = Instant::now() + Duration::from_secs(5);
            target = actor.spawn.identity;
        } else if !attack_sent && (spell || Instant::now() >= attack_after) {
            session.attack(actor.spawn.identity)?;
            attack_sent = true;
            attack_after = Instant::now() + Duration::from_secs(30);
            target = actor.spawn.identity;
        }
        thread::sleep(Duration::from_millis(50));
    }
    fixture_item_request(&session, spare.identity, 6, 5)?;
    wait_fixture_slot(&session, spare.identity, 0)?;
    fixture_item_request(&session, original_off.identity, 4, 5)?;
    wait_fixture_slot(&session, original_off.identity, 5)?;
    let state = session.status(None).ok_or("Missing final fixture state")?;
    let events = session.npcs(None).ok_or("Missing final actor state")?;
    let observed:Vec<_>=events.events.iter().map(|(_,_,event)|match event {
        sandbox_net::combat::Event::Pickup{actor,position}=>json!({"type":1101,"action":3,"actor":actor,"position":position}),
        sandbox_net::combat::Event::PickupStarted{actor,position}=>json!({"type":"localPickupPresentation","actor":actor,"position":position}),
        sandbox_net::combat::Event::AttackStarted(p)=>json!({"presentationOnly":true,"actor":p.actor,"target":p.target}),
        sandbox_net::combat::Event::CastStarted{actor,skill,level}=>json!({"presentationOnly":true,"castStarted":true,"actor":actor,"skill":skill,"level":level}),
        sandbox_net::combat::Event::Interaction(p)=>json!({"type":1022,"actor":p.actor,"target":p.target,"kind":p.kind,"value":p.value,"extra":p.extra}),
        sandbox_net::combat::Event::Spell(p)=>json!({"type":1105,"actor":p.actor,"skill":p.skill,"level":p.level,"targets":p.targets,"sourcePosition":p.source_position}),
        sandbox_net::combat::Event::RoleEffect(p)=>json!({"type":1015,"actor":p.actor,"names":p.names}),
    }).collect();
    let report = json!({"disposableFixtureOnly":true,"workingServerChanged":false,"baselineChanged":false,"fixtureGameplayChanged":true,"walkSteps":sent,"target":target,"spellAttempts":spell_attempts,"spellRequestSent":spell_sent,"spellResultObserved":spell,"attackRequestSent":attack_sent,"attackResultObserved":melee,"killObserved":killed,"events":observed,"messages":state.messages.iter().map(|m| json!({"channel":m.channel,"sender":m.sender,"recipient":m.recipient,"text":m.text,"color":m.color})).collect::<Vec<_>>(),"attributes":state.attributes});
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    if !spell || !melee {
        return Err("Native combat fixture incomplete; inspect report".into());
    }
    Ok(())
}
pub(super) fn wait_fixture_slot(session: &Session, identity: u32, slot: u8) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline {
        if session.status(None).is_some_and(|s| {
            s.items
                .iter()
                .any(|i| i.identity == identity && i.slot == slot)
        }) {
            return Ok(());
        }
        if let Ok(Event::Failed(error)) = session.events.try_recv() {
            return Err(error.into());
        }
        thread::sleep(Duration::from_millis(20));
    }
    Err("Fixture equipment acknowledgement timed out".into())
}
pub(super) fn fixture_item_request(
    session: &Session,
    identity: u32,
    kind: u16,
    slot: u32,
) -> Result<()> {
    // Retry only pre-submission stale-snapshot rejection. Never resend an
    // accepted request or retry a missing acknowledgement.
    for _ in 0..5 {
        let revision = session
            .status(None)
            .ok_or("Missing fixture inventory")?
            .revision;
        match session.item_request(revision, identity, kind, slot) {
            Err(error) if error.to_string() == "Inventory changed; select the item again" => {
                continue;
            }
            result => return Ok(result?),
        }
    }
    Err("Fixture inventory kept changing before submission".into())
}
