use super::*;
pub(super) fn registration_reply(text: &str, channel: u16) -> Vec<u8> {
    let mut bytes = vec![0; 25];
    bytes[2..4].copy_from_slice(&1004_u16.to_le_bytes());
    bytes[8..10].copy_from_slice(&channel.to_le_bytes());
    bytes[24] = 4;
    for text in ["SYSTEM", "ALLUSERS", "", text] {
        bytes.push(text.len() as u8);
        bytes.extend_from_slice(text.as_bytes());
    }
    bytes.extend_from_slice(&[0xa1, 0xb2, 0xc3]);
    let length = bytes.len() as u16;
    bytes[..2].copy_from_slice(&length.to_le_bytes());
    bytes
}
pub(super) fn check_case(root: &Path, case: &'static str, vector: &Value) -> Result<Value> {
    let auth = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let game = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let auth_address = auth.local_addr()?;
    let game_address = game.local_addr()?;
    let (ready, accepted) = mpsc::sync_channel(1);
    let auth_thread = thread::spawn(move || {
        if case == "creation" {
            fixture_account(
                auth.try_clone().map_err(|e| e.to_string())?,
                case,
                ready.clone(),
            )
            .map_err(|e| e.to_string())?;
        }
        fixture_account(
            auth,
            if case == "creation" {
                "creation-entry"
            } else {
                case
            },
            ready,
        )
        .map_err(|e| e.to_string())
    });
    let mut unused_game = Some(game);
    let game_thread = if ["success", "bad-footer", "creation"].contains(&case) {
        let seed = reference(root)?;
        let vector = vector.clone();
        let listener = unused_game.take().unwrap();
        Some(thread::spawn(move || {
            if case == "creation" {
                fixture_game(
                    listener.try_clone().map_err(|e| e.to_string())?,
                    seed.clone(),
                    vector.clone(),
                    case,
                )
                .map_err(|e| e.to_string())?;
            }
            fixture_game(
                listener,
                seed,
                vector,
                if case == "creation" {
                    "creation-entry"
                } else {
                    case
                },
            )
            .map_err(|e| e.to_string())
        }))
    } else {
        None
    };
    let login = Login::new(
        auth_address,
        Some(game_address),
        "WireRealm",
        "fixture",
        "vector",
    )?;
    let session = Session::start(root.join("assets/5065/Conquer.exe"), login)?;
    let mut phases = Vec::new();
    let mut received = false;
    let mut world_received = false;
    let mut failed = false;
    let mut creation_rejected = false;
    let mut creation_accepted = false;
    if case == "cancel" {
        accepted.recv_timeout(Duration::from_secs(10))?;
    } else {
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            match session.events.recv_timeout(Duration::from_secs(1)) {
                Ok(Event::Phase(phase)) => phases.push(format!("{phase:?}")),
                Ok(Event::Character(character)) => {
                    if character.identity != 0x12345678
                        || character.name
                            != if case == "creation" {
                                "NewArcher"
                            } else {
                                "Hero"
                            }
                        || character.level != if case == "creation" { 1 } else { 130 }
                        || case == "creation"
                            && (character.lookface != 2002 || character.profession != 40)
                    {
                        return Err("Incorrect server character snapshot".into());
                    }
                    received = true;
                }
                Ok(Event::World(world)) => {
                    let location = world.location;
                    let npcs = session
                        .npcs(None)
                        .ok_or("Missing NPC visibility snapshot")?
                        .npcs;
                    if npcs.len() != 1
                        || npcs[0].identity != 968
                        || npcs[0].x != 438
                        || npcs[0].name.as_deref() != Some("Shop")
                    {
                        return Err(
                            "NPC spawn/update/despawn did not survive fragmented transport".into(),
                        );
                    }
                    if world.items.len() != 2
                        || world.items[0].identity != 91
                        || world.items[0].kind != 480339
                        || world.items[1].slot != 5
                    {
                        return Err("Initial inventory update/ownership isolation failed".into());
                    }
                    if !received || location.map != 1002 || location.x != 430 || location.y != 378 {
                        return Err("Incorrect synchronized world location".into());
                    }
                    world_received = true;
                    check_movement(&session)?;
                    let telemetry = session.telemetry();
                    let date = telemetry
                        .calendar(Instant::now())
                        .ok_or("Fragmented native server clock was not decoded")?;
                    if telemetry.ping_ms.is_none()
                        || (date.year, date.month, date.day, date.weekday) != (2026, 12, 5, 6)
                    {
                        return Err("Synthetic encrypted telemetry exchange failed".into());
                    }
                    break;
                }
                Ok(Event::Failed(_)) => {
                    failed = true;
                    break;
                }
                Ok(Event::CreationRequired) if case == "creation" => {
                    session.create_character("TakenName", 2002, 40)?
                }
                Ok(Event::CreationRejected(message)) if case == "creation" => {
                    if message != "That name is already in use." {
                        return Err("Wrong creation error".into());
                    }
                    creation_rejected = true;
                    session.create_character("NewArcher", 2002, 40)?;
                }
                Ok(Event::CreationAccepted) if case == "creation" => creation_accepted = true,
                Ok(
                    Event::CreationRequired | Event::CreationAccepted | Event::CreationRejected(_),
                ) => return Err("Existing-character fixture unexpectedly entered creation".into()),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(_) => break,
            }
        }
    }
    let packets = session.received_packets();
    drop(session);
    auth_thread
        .join()
        .map_err(|_| "Account fixture panicked")??;
    if let Some(thread) = game_thread {
        thread.join().map_err(|_| "Game fixture panicked")??;
    }
    if let Some(listener) = unused_game {
        listener.set_nonblocking(true)?;
        if listener.accept().is_ok() {
            return Err("Game connection happened after failed/cancelled account login".into());
        }
    }
    if ["success", "creation"].contains(&case) {
        if case == "creation" && (!creation_rejected || !creation_accepted) {
            return Err("Creation rejection/retry/acceptance was not observed".into());
        }
        let mut expected = [
            Phase::ConnectingAccount,
            Phase::Authenticating,
            Phase::ConnectingGame,
            Phase::KeyExchange,
            Phase::WaitingForCharacter,
            Phase::CharacterReceived,
            Phase::WaitingForWorld,
            Phase::WorldReceived,
        ]
        .map(|p| format!("{p:?}"))
        .to_vec();
        if case == "creation" {
            let mut first = expected[..5].to_vec();
            first.append(&mut expected);
            expected = first;
        }
        if !received || !world_received || failed || phases != expected || packets < 8 {
            return Err("Online success state sequence did not complete".into());
        }
    } else if case != "cancel" && (!failed || received) {
        return Err("Invalid session was accepted as a character".into());
    }
    Ok(
        json!({"case":case,"passed":true,"receivedCharacter":received,"receivedWorld":world_received,"expectedFailure":failed,"receivedPackets":packets,"phases":phases}),
    )
}
pub(super) fn wait_motion(
    session: &Session,
    predicate: impl Fn(sandbox_net::movement::Snapshot) -> bool,
) -> Result<sandbox_net::movement::Snapshot> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Some(snapshot) = session.movement()
            && predicate(snapshot)
        {
            return Ok(snapshot);
        }
        if let Some(Event::Failed(error)) = session
            .events
            .try_iter()
            .find(|event| matches!(event, Event::Failed(_)))
        {
            return Err(error.into());
        }
        thread::sleep(Duration::from_millis(10));
    }
    Err("Movement response timed out".into())
}
pub(super) fn check_movement(session: &Session) -> Result<()> {
    use sandbox_net::movement::Plan;
    if !session.plan(Plan::Route {
        epoch: 0,
        from: [430, 378],
        cells: vec![[431, 378], [432, 378]],
        running: false,
        durations: [Duration::from_millis(600).into(); 4],
    })? {
        return Err("Initial movement plan rejected".into());
    }
    let correction = wait_motion(session, |s| s.epoch == 1)?;
    if correction.destination() != [430, 378] {
        return Err("Server correction was not authoritative".into());
    }
    if session.plan(Plan::Route {
        epoch: 0,
        from: [430, 378],
        cells: vec![[431, 378]],
        running: true,
        durations: [Duration::from_millis(200).into(); 4],
    })? {
        return Err("Stale route survived correction".into());
    }
    session.plan(Plan::Jump {
        epoch: 1,
        from: [430, 378],
        to: [432, 378],
        duration: Duration::from_millis(500).into(),
        facing: 6,
    })?;
    let snapshot = wait_motion(session, |s| s.confirmed == Some([432, 378]))?;
    if snapshot.epoch != 1 || snapshot.sent != 2 {
        return Err("Jump echo replayed movement or stale route was sent".into());
    }
    session.plan(Plan::Route {
        epoch: 1,
        from: [432, 378],
        cells: vec![[433, 378], [432, 378], [433, 378], [432, 378]],
        running: true,
        durations: [Duration::from_millis(200).into(); 4],
    })?;
    wait_motion(session, |s| s.sent == 6)?;
    check_interactions(session)
}
pub(super) fn wait_dialog(session: &Session) -> Result<sandbox_net::dialog::Snapshot> {
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        let page = session.dialog();
        if page.visible && !page.awaiting {
            return Ok(page);
        }
        thread::sleep(Duration::from_millis(10));
    }
    Err("Synthetic NPC page timed out".into())
}
