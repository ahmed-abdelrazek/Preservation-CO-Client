use super::*;
pub fn movement_probe(args: &[OsString]) -> Result<()> {
    if args.len() != 6 {
        return Err("lab-movement-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json> <adjacent-x> <adjacent-y> (check target collision first)".into());
    }
    let (root, output) = paths(&[args[0].clone(), args[3].clone()])?;
    let account: SocketAddr = args[1].to_str().ok_or("Invalid endpoint")?.parse()?;
    let game: SocketAddr = args[2].to_str().ok_or("Invalid endpoint")?.parse()?;
    if !account.ip().is_loopback() || !game.ip().is_loopback() {
        return Err("Movement probe is restricted to the private loopback lab".into());
    }
    let target = [
        args[4].to_str().ok_or("Invalid x")?.parse::<u16>()?,
        args[5].to_str().ok_or("Invalid y")?.parse::<u16>()?,
    ];
    let (mut session, mut world) = enter_world(&root, account, game)?;
    require_lab_fixture(&world, "Movement probe")?;
    let start = [world.location.x, world.location.y];
    let map = world.location.map;
    let identity = world.character.identity;
    sandbox_net::movement::direction(start, target)?;
    let signature = |world: &packet::World| {
        world
            .items
            .iter()
            .map(|i| (i.identity, i.kind, i.slot, i.color))
            .collect::<Vec<_>>()
    };
    let initial_items = signature(&world);
    let mut stages = Vec::new();
    let mut failure = None;
    for (kind, to) in [
        ("walk", target),
        ("run", start),
        ("jump", target),
        ("jump-return", start),
    ] {
        let from = [world.location.x, world.location.y];
        let snapshot = session.movement().ok_or("Missing native movement state")?;
        let plan = if kind.starts_with("jump") {
            sandbox_net::movement::Plan::Jump {
                epoch: snapshot.epoch,
                from,
                to,
                duration: Duration::from_millis(900).into(),
                facing: u16::from(sandbox_net::movement::direction(from, to)?),
            }
        } else {
            sandbox_net::movement::Plan::Route {
                epoch: snapshot.epoch,
                from,
                cells: vec![to],
                running: kind == "run",
                durations: [Duration::from_millis(600).into(); 4],
            }
        };
        if let Err(error) = session.plan(plan) {
            failure = Some(error.to_string());
            break;
        }
        thread::sleep(Duration::from_millis(1200));
        let sent = session.movement().ok_or("Missing sent movement state")?;
        drop(session);
        thread::sleep(Duration::from_millis(1500));
        match enter_world(&root, account, game) {
            Ok((next, received)) => {
                session = next;
                world = received;
            }
            Err(error) => {
                failure = Some(error.to_string());
                // A new handle is required for the shared cleanup path.
                thread::sleep(Duration::from_secs(2));
                let pair = enter_world(&root, account, game)?;
                session = pair.0;
                world = pair.1;
                break;
            }
        }
        let observed = [world.location.x, world.location.y];
        let accepted = world.character.identity == identity
            && world.location.map == map
            && observed == to
            && signature(&world) == initial_items;
        stages.push(json!({"kind":kind,"from":from,"requested":to,"observedAfterFreshAdmission":observed,"accepted":accepted,"sentPackets":sent.sent,"jumpEchoPosition":sent.confirmed}));
        if !accepted {
            failure = Some(format!(
                "Native server did not confirm {kind} target/inventory"
            ));
            break;
        }
    }
    let mut restored = world.location.map == map && [world.location.x, world.location.y] == start;
    if !restored && world.location.map == map {
        let snapshot = session.movement().ok_or("Missing rescue movement state")?;
        let from = [world.location.x, world.location.y];
        let plan = sandbox_net::movement::Plan::Jump {
            epoch: snapshot.epoch,
            from,
            to: start,
            duration: Duration::from_millis(900).into(),
            facing: u16::from(sandbox_net::movement::direction(from, start)?),
        };
        session.plan(plan)?;
        thread::sleep(Duration::from_millis(1200));
        drop(session);
        thread::sleep(Duration::from_millis(1500));
        let (last, received) = enter_world(&root, account, game)?;
        session = last;
        world = received;
        restored = world.location.map == map && [world.location.x, world.location.y] == start;
    }
    drop(session);
    let success = failure.is_none() && stages.len() == 4 && restored;
    let report = json!({"schema":1,"syntheticOnly":false,"nativeMovementObserved":success,"originalPositionRestored":restored,"identity":identity,"map":map,"original":start,"final":[world.location.x,world.location.y],"itemSignaturePreserved":signature(&world)==initial_items,"stages":stages,"error":failure,"fullGameplayVerified":false});
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    if !success {
        return Err(
            "Native movement check failed; inspect private receipt and restored position".into(),
        );
    }
    println!(
        "Native walk/run/jump verified by fresh admissions; original position and item signature preserved"
    );
    Ok(())
}

/// Opens and cancels a nearby NPC page; does not select a reward/travel/spending link.
pub fn dialog_probe(args: &[OsString]) -> Result<()> {
    if args.len() != 5 {
        return Err("lab-dialog-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json> <npc-id>".into());
    }
    let (root, output) = paths(&[args[0].clone(), args[3].clone()])?;
    let account: SocketAddr = args[1].to_str().ok_or("Invalid endpoint")?.parse()?;
    let game: SocketAddr = args[2].to_str().ok_or("Invalid endpoint")?.parse()?;
    if !account.ip().is_loopback() || !game.ip().is_loopback() {
        return Err("Dialog probe requires private loopback endpoints".into());
    }
    let id: u32 = args[4].to_str().ok_or("Invalid NPC ID")?.parse()?;
    let (session, world) = enter_world(&root, account, game)?;
    require_lab_fixture(&world, "Dialog probe")?;
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until
        && !session
            .npcs(None)
            .is_some_and(|s| s.npcs.iter().any(|n| n.identity == id))
    {
        thread::sleep(Duration::from_millis(20));
    }
    session.contact(id)?;
    let until = Instant::now() + Duration::from_secs(8);
    let page = loop {
        let page = session.dialog();
        if page.visible && !page.awaiting {
            break page;
        }
        if let Some(Event::Failed(error)) = session
            .events
            .try_iter()
            .find(|e| matches!(e, Event::Failed(_)))
        {
            return Err(error.into());
        }
        if Instant::now() >= until {
            return Err("NPC dialog response timed out".into());
        }
        thread::sleep(Duration::from_millis(20));
    };
    session.answer(page.revision, 255, "")?;
    thread::sleep(Duration::from_millis(150));
    let after = session.movement().ok_or("Missing position after dialog")?;
    if after.location != world.location {
        return Err("Dialog open/close unexpectedly changed location".into());
    }
    let report = json!({"schema":1,"syntheticOnly":false,"npc":id,"map":world.location.map,"x":world.location.x,"y":world.location.y,"text":page.text,"options":page.options,"input":page.input,"portrait":page.portrait,"cancelled":!session.dialog().visible,"noChoiceSelected":true});
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    println!("Native NPC dialog received and cancelled without selecting a gameplay choice");
    Ok(())
}
