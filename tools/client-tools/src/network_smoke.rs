//! Synthetic loopback integration checks and an explicit private admin lab probe.
use crate::Result;
use num_bigint::BigUint;
use sandbox_net::{
    crypto::{self, AccountCipher, Blowfish, Cfb},
    packet,
    session::{Event, Login, Phase, Session},
};
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

fn unhex(text: &str) -> Result<Vec<u8>> {
    if text.len() > 8192 || !text.len().is_multiple_of(2) {
        return Err("Invalid smoke hex".into());
    }
    text.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| Ok(u8::from_str_radix(std::str::from_utf8(b)?, 16)?))
        .collect()
}
fn accept(listener: TcpListener) -> Result<TcpStream> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                // Winsock accept can inherit the listener's nonblocking mode.
                stream.set_nonblocking(false)?;
                stream.set_read_timeout(Some(Duration::from_secs(5)))?;
                stream.set_write_timeout(Some(Duration::from_secs(5)))?;
                return Ok(stream);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(5))
            }
            Err(e) => return Err(e.into()),
        }
    }
}
fn context(seed: &Blowfish, key: &[u8], iv: &[u8]) -> Result<Cfb> {
    Ok(Cfb {
        cipher: seed.clone().keyed(key)?,
        iv: iv.try_into()?,
        index: 0,
    })
}
fn client_packet(stream: &mut TcpStream, cipher: &mut Cfb) -> Result<Vec<u8>> {
    let mut header = [0; 4];
    stream.read_exact(&mut header)?;
    cipher.decrypt(&mut header);
    let length = usize::from(packet::word(&header, 0)?);
    if !(4..=1024).contains(&length) {
        return Err("Invalid client fixture frame size".into());
    }
    let mut bytes = vec![0; length + 8];
    bytes[..4].copy_from_slice(&header);
    stream.read_exact(&mut bytes[4..])?;
    cipher.decrypt(&mut bytes[4..]);
    packet::frame(&bytes, b"TQClient")?.ok_or("Incomplete client fixture frame")?;
    bytes.truncate(length);
    Ok(bytes)
}
fn reference(root: &Path) -> Result<Blowfish> {
    Ok(crypto::native_seed(&fs::read(
        root.join("assets/5065/Conquer.exe"),
    )?)?)
}
fn gameplay_packet(stream: &mut TcpStream, rx: &mut Cfb, tx: &mut Cfb) -> Result<Vec<u8>> {
    for _ in 0..4 {
        let mut bytes = client_packet(stream, rx)?;
        if packet::word(&bytes, 2)? == 1009
            && sandbox_net::items::Action::decode(&bytes)?.kind == 27
        {
            bytes.extend_from_slice(b"TQServer");
            tx.encrypt(&mut bytes);
            stream.write_all(&bytes)?;
        } else {
            return Ok(bytes);
        }
    }
    Err("Excessive synthetic ping traffic".into())
}
pub fn map_cell(args: &[OsString]) -> Result<()> {
    if args.len() != 4 {
        return Err("map-cell <repo> <map-id> <x> <y>".into());
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let number =
        |i: usize| -> Result<u32> { Ok(args[i].to_str().ok_or("Invalid cell argument")?.parse()?) };
    let id = number(1)?;
    let x = number(2)?;
    let y = number(3)?;
    let mut assets = crate::assets::Assets::open(&root.join("assets/5065"))?;
    let map = crate::map::Map::load(&mut assets, id)?;
    if x >= map.data.width || y >= map.data.height {
        return Err("Cell outside map".into());
    }
    println!(
        "{}",
        json!({"map":id,"x":x,"y":y,"walkable":map.walkable([i32::try_from(x)?,i32::try_from(y)?])})
    );
    Ok(())
}
fn fixture_account(
    listener: TcpListener,
    case: &'static str,
    ready: mpsc::SyncSender<()>,
) -> Result<()> {
    let mut stream = accept(listener)?;
    let mut incoming = [0; 52];
    stream.read_exact(&mut incoming)?;
    let mut rx = AccountCipher::new(false);
    rx.apply(&mut incoming);
    packet::sized(&incoming, 1051, 52)?;
    if incoming.len() != 52
        || packet::fixed(&incoming, 4)? != b"fixture"
        || packet::fixed(&incoming, 36)? != b"WireRealm"
    {
        return Err("Account fixture received incorrect fields".into());
    }
    let mut secret = [0; 16];
    secret[..6].copy_from_slice(b"vector");
    if incoming[20..36] != crypto::rc5_encrypt(crypto::PASSWORD_KEY, secret) {
        return Err("Account password field mismatch".into());
    }
    let _ = ready.try_send(());
    if case == "cancel" {
        if stream.read(&mut [0; 1])? != 0 {
            return Err("Cancelled account socket is still active".into());
        }
        return Ok(());
    }
    let mut redirect = vec![0; 32];
    redirect[..2].copy_from_slice(&32_u16.to_le_bytes());
    redirect[2..4].copy_from_slice(&1055_u16.to_le_bytes());
    let id: u32 = if case == "reject" { 0 } else { 0x12345678 };
    redirect[4..8].copy_from_slice(&id.to_le_bytes());
    redirect[8..12].copy_from_slice(&0x90abcdef_u32.to_le_bytes());
    redirect[12..21].copy_from_slice(b"127.0.0.1");
    // Native client ignores this trailing field. The explicit game override
    // supplies the synthetic listener instead, so this is deliberately wrong.
    redirect[28..32].copy_from_slice(&1_u32.to_le_bytes());
    if case == "success" {
        let mut clock = vec![0; 36];
        clock[0] = 36;
        clock[2..4].copy_from_slice(&1033_u16.to_le_bytes());
        for (offset, value) in [
            (8, 126_u32),
            (12, 11),
            (16, 338),
            (20, 5),
            (24, 3),
            (28, 45),
            (32, 59),
        ] {
            clock[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        clock.extend_from_slice(&redirect);
        redirect = clock;
    }
    AccountCipher::new(false).apply(&mut redirect);
    if case == "partial-account" {
        stream.write_all(&redirect[..2])?;
        return Ok(());
    }
    for part in redirect.chunks(3) {
        stream.write_all(part)?;
    }
    if case != "reject" {
        let mut ack = [0; 28];
        stream.read_exact(&mut ack)?;
        rx.apply(&mut ack);
        packet::sized(&ack, 1052, 28)?;
        if packet::dword(&ack, 4)? != id || packet::fixed(&ack, 12)? != b"res.dat" {
            return Err("Account acknowledgement fields/counter mismatch".into());
        }
    }
    Ok(())
}
fn paths(args: &[OsString]) -> Result<(std::path::PathBuf, std::path::PathBuf)> {
    if args.len() != 2 {
        return Err("network-smoke <repo> <new-private-report.json>".into());
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let output = Path::new(&args[1]).to_path_buf();
    if output.exists()
        || !output
            .parent()
            .ok_or("Missing report parent")?
            .canonicalize()?
            .starts_with(root.join("private-validation").canonicalize()?)
    {
        return Err("Use a new private-validation report file".into());
    }
    Ok((root, output))
}
pub fn run(args: &[OsString]) -> Result<()> {
    let (root, output) = paths(args)?;
    let fixture: Value =
        serde_json::from_slice(&fs::read(root.join("tools/protocol/vectors.json"))?)?;
    let vector = &fixture["vectors"][0];
    let mut results = Vec::new();
    for case in [
        "success",
        "creation",
        "reject",
        "partial-account",
        "bad-footer",
        "cancel",
    ] {
        results.push(
            check_case(&root, case, vector)
                .map_err(|e| format!("Network smoke case {case}: {e}"))?,
        );
    }
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    serde_json::to_writer_pretty(
        file,
        &json!({"schema":1,"syntheticOnly":true,"socketIntegrationVerified":true,"nativeServerVerified":false,"onlineWorldPlayable":false,"cases":results}),
    )?;
    println!(
        "Six synthetic loopback account/game session cases passed; native interoperability remains separate"
    );
    Ok(())
}
pub fn probe(args: &[OsString]) -> Result<()> {
    if !(4..=5).contains(&args.len()) {
        return Err("lab-session-probe <repo> <account-IP:port> <game-IP:port> <new-private-report.json> [observe-seconds:0..30] (private admin fixture only)".into());
    }
    let observation: u64 = args
        .get(4)
        .map(|s| s.to_str().ok_or("Invalid observation duration"))
        .transpose()?
        .unwrap_or("0")
        .parse()?;
    if observation > 30 {
        return Err("Observation is limited to 30 seconds".into());
    }
    let (root, output) = paths(&[args[0].clone(), args[3].clone()])?;
    let account: SocketAddr = args[1].to_str().ok_or("Invalid endpoint")?.parse()?;
    let game: SocketAddr = args[2].to_str().ok_or("Invalid endpoint")?.parse()?;
    if !account.ip().is_loopback() || !game.ip().is_loopback() {
        return Err("The explicit lab probe only accepts host-loopback endpoints".into());
    }
    let session = Session::start(
        root.join("assets/5065/Conquer.exe"),
        Login::new(account, Some(game), "Lab5065", "admin", "admin")?,
    )?;
    let mut phases = Vec::new();
    let mut character = None;
    let mut world = None;
    let mut failure = None;
    let mut observed_until = None;
    let deadline = Instant::now() + Duration::from_secs(45);
    while Instant::now() < deadline {
        if observed_until.is_some_and(|until| Instant::now() >= until) {
            break;
        }
        match session.events.recv_timeout(Duration::from_secs(1)) {
            Ok(Event::Phase(phase)) => phases.push(format!("{phase:?}")),
            Ok(Event::Character(info)) => {
                character = Some(
                    json!({"identity":info.identity,"name":info.name,"level":info.level,"profession":info.profession,"lookface":info.lookface,"hair":info.hair,"health":info.health,"rawHex":info.raw.iter().map(|b|format!("{b:02x}")).collect::<String>()}),
                );
            }
            Ok(Event::World(snapshot)) => {
                let location = snapshot.location;
                let items: Vec<_> = snapshot.items.iter().map(|item|json!({"identity":item.identity,"kind":item.kind,"mode":item.mode,"slot":item.slot,"color":item.color,"rawHex":item.raw.iter().map(|b|format!("{b:02x}")).collect::<String>()})).collect();
                world = Some(
                    json!({"map":location.map,"x":location.x,"y":location.y,"facing":location.facing,"items":items}),
                );
                if observation == 0 {
                    break;
                }
                observed_until = Some(Instant::now() + Duration::from_secs(observation));
            }
            Ok(Event::Failed(error)) => {
                failure = Some(error);
                break;
            }
            Ok(Event::CreationRequired | Event::CreationAccepted | Event::CreationRejected(_)) => {
                return Err("Native probe account unexpectedly entered creation".into());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => break,
        }
    }
    let received = session.received_packets();
    let entities = session.npcs(None).ok_or("Missing entity snapshot")?;
    let actors:Vec<_>=entities.actors.iter().map(|a|json!({"identity":a.spawn.identity,"lookface":a.spawn.lookface,"name":a.spawn.name(),"position":a.position,"rawHex":a.spawn.raw.iter().map(|b|format!("{b:02x}")).collect::<String>()})).collect();
    let skills: Vec<_> = session.status(None).map_or_else(Vec::new, |s| {
        s.skills
            .iter()
            .map(|k| json!({"identity":k.identity,"level":k.level,"experience":k.experience}))
            .collect()
    });
    let npcs: Vec<_> = session.npcs(None).ok_or("Missing entity snapshot")?.npcs.iter()
        .map(|npc|json!({"identity":npc.identity,"x":npc.x,"y":npc.y,"lookface":npc.lookface,"kind":npc.kind,"sort":npc.sort,"name":npc.name,"rawHex":npc.raw.iter().map(|b|format!("{b:02x}")).collect::<String>()})).collect();
    drop(session);
    let accepted = character.is_some();
    let synchronized = world.is_some();
    let observation_completed =
        observation == 0 || observed_until.is_some_and(|until| Instant::now() >= until);
    let report = json!({"schema":5,"syntheticOnly":false,"nativeAdmissionObserved":accepted,"nativeWorldEntryObserved":synchronized,"onlineWorldPlayable":false,"observationSeconds":observation,"observationCompleted":observation_completed,"phases":phases,"character":character,"world":world,"npcs":npcs,"actors":actors,"skills":skills,"receivedPackets":received,"error":failure});
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
        &report,
    )?;
    if !accepted || !synchronized || !observation_completed || failure.is_some() {
        return Err(
            "Lab session did not synchronize world entry; inspect the private diagnostic report"
                .into(),
        );
    }
    println!(
        "Private lab synchronized native world entry and equipment; this transport probe does not render a world"
    );
    Ok(())
}
fn enter_world(
    root: &Path,
    account: SocketAddr,
    game: SocketAddr,
) -> Result<(Session, packet::World)> {
    let session = Session::start(
        root.join("assets/5065/Conquer.exe"),
        Login::new(account, Some(game), "Lab5065", "admin", "admin")?,
    )?;
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        match session.events.recv_timeout(Duration::from_secs(1)) {
            Ok(Event::World(world)) => return Ok((session, world)),
            Ok(Event::Failed(error)) => return Err(error.into()),
            _ => {}
        }
    }
    Err("Native movement probe could not enter the world".into())
}
/// The movement and dialog probes act on the admin lab fixture only; refuse
/// any other character before they send a single gameplay packet.
fn require_lab_fixture(world: &packet::World, probe: &str) -> Result<()> {
    if world.character.identity != 4983955 || world.character.name != "Test[PM]" {
        return Err(format!(
            "{probe} only runs against the Test[PM] lab fixture; nothing was sent"
        )
        .into());
    }
    Ok(())
}
/// Explicit, loopback-only fixture maintenance: two one-cell steps and two
/// jumps, checked by fresh admission after each, ending at the original tile.
use game_fixture::fixture_game;
mod game_fixture;
use handshake::*;
mod handshake;
pub use items::*;
mod items;
pub use combat::combat_probe;
mod combat;
pub use creation::creation_probe;
mod creation;
pub use interactions::*;
mod interactions;
