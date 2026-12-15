use super::*;
pub fn creation_probe(args: &[OsString]) -> Result<()> {
    if args.len() != 7 {
        return Err("lab-create-probe <repo> <fixture-account-IP:port> <fixture-game-IP:port> <new-report> <name> <body> <profession>".into());
    }
    let (root, output) = paths(&[args[0].clone(), args[3].clone()])?;
    let account: SocketAddr = args[1]
        .to_str()
        .ok_or("Invalid account endpoint")?
        .parse()?;
    let game: SocketAddr = args[2].to_str().ok_or("Invalid game endpoint")?.parse()?;
    if !account.ip().is_loopback()
        || !game.ip().is_loopback()
        || account.port() == 9958
        || game.port() == 5816
    {
        return Err("Creation tests require separate disposable-fixture loopback ports".into());
    }
    let name = args[4].to_str().ok_or("Invalid fixture character name")?;
    let body: u16 = args[5].to_str().ok_or("Invalid body")?.parse()?;
    let profession: u16 = args[6].to_str().ok_or("Invalid profession")?.parse()?;
    let session = Session::start(
        root.join("assets/5065/Conquer.exe"),
        Login::new(account, Some(game), "Lab5065", "admin", "admin")?,
    )?;
    let mut submitted = false;
    let mut accepted = false;
    let mut failure = None;
    let mut observed = None;
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        match session.events.recv_timeout(Duration::from_millis(200)) {
            Ok(Event::CreationRequired) if !submitted => {
                session.create_character(name, body, profession)?;
                submitted = true;
            }
            Ok(Event::CreationAccepted) if submitted => accepted = true,
            Ok(Event::CreationRejected(message) | Event::Failed(message)) => {
                failure = Some(message);
                break;
            }
            Ok(Event::Character(_)) if !submitted => {
                failure = Some(
                    "Fixture already has a character; preserved without sending registration"
                        .into(),
                );
                break;
            }
            Ok(Event::World(world)) => {
                if !submitted
                    || !accepted
                    || world.character.name != name
                    || world.character.lookface % 10000 != u32::from(body)
                    || u16::from(world.character.profession) != profession
                    || world.character.level != 1
                {
                    failure = Some(
                        "Native creation result did not match requested name/body/class/level"
                            .into(),
                    );
                    break;
                }
                observed = Some(
                    json!({"identity":world.character.identity,"name":world.character.name,"body":world.character.lookface%10000,"profession":world.character.profession,"level":world.character.level,"map":world.location.map,"x":world.location.x,"y":world.location.y,"items":world.items.len(),"attributes":session.status(None).map(|s|s.attributes)}),
                );
                break;
            }
            Ok(_) | Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => break,
        }
    }
    let passed = observed.is_some() && failure.is_none();
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &json!({"schema":1,"disposableFixtureRequired":true,"nativeCreationObserved":passed,"registrationSubmitted":submitted,"registrationAccepted":accepted,"movementSent":false,"world":observed,"error":failure}),
    )?;
    drop(session);
    if !passed {
        return Err("Native fixture creation did not complete; inspect private report".into());
    }
    println!(
        "Native disposable creation and world entry verified: {name}, body {body}, profession {profession}"
    );
    Ok(())
}
