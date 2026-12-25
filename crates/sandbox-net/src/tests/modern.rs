use super::tls_fixture;
use crate::creation::{Talk, broadcast, broadcast_with};
use crate::dialog;
use crate::friends::{FriendPacket, TradeBuddyPacket};
use crate::guild::{Guild, SyndicatePacket};
use crate::packet::{self, NpcInfo, user_info_with};
use crate::profile::{Endpoint, Profile, TextEncoding, TlsConfig};
use crate::session::{Event, Login, Session};
use crate::team::TeamMemberPacket;
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

fn server_config(cert_pem: &str, key_pem: &str) -> Arc<rustls::ServerConfig> {
    let certs: Vec<_> = CertificateDer::pem_slice_iter(cert_pem.as_bytes())
        .map(|c| c.unwrap())
        .collect();
    let key = PrivateKeyDer::from_pem_slice(key_pem.as_bytes()).unwrap();
    let provider = Arc::new(rustls_graviola::default_provider());
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .unwrap();
    Arc::new(config)
}

fn accept_tls(
    listener: &TcpListener,
    config: Arc<rustls::ServerConfig>,
) -> rustls::StreamOwned<rustls::ServerConnection, TcpStream> {
    let (mut stream, _) = listener.accept().unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut conn = rustls::ServerConnection::new(config).unwrap();
    while conn.is_handshaking() {
        conn.complete_io(&mut stream).unwrap();
    }
    rustls::StreamOwned::new(conn, stream)
}

fn read_plain(stream: &mut impl Read) -> Vec<u8> {
    let mut head = [0_u8; 4];
    stream.read_exact(&mut head).unwrap();
    let len = u16::from_le_bytes([head[0], head[1]]) as usize;
    let mut out = vec![0_u8; len];
    out[..4].copy_from_slice(&head);
    stream.read_exact(&mut out[4..]).unwrap();
    out
}

fn read_non_ping_plain(stream: &mut impl Read) -> Vec<u8> {
    loop {
        let pkt = read_plain(stream);
        if packet::word(&pkt, 2).ok() == Some(1009)
            && crate::items::Action::decode(&pkt).is_ok_and(|a| a.kind == 27)
        {
            continue;
        }
        return pkt;
    }
}

fn write_plain(stream: &mut impl Write, bytes: &[u8]) {
    stream.write_all(bytes).unwrap();
    stream.flush().unwrap();
}

#[test]
fn modern_tls13_end_to_end_session_and_utf8_roundtrip() {
    let ok_cfg = server_config(tls_fixture::OK_CERT, tls_fixture::OK_KEY);
    let auth_listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let game_listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let auth_port = auth_listener.local_addr().unwrap().port();
    let game_port = game_listener.local_addr().unwrap().port();

    let auth_cfg = ok_cfg.clone();
    let auth_thread = thread::spawn(move || {
        let mut tls = accept_tls(&auth_listener, auth_cfg);
        let login = read_plain(&mut tls);
        assert_eq!(login.len(), 52);
        assert_eq!(packet::word(&login, 2).unwrap(), 1051);
        assert_eq!(packet::fixed(&login, 4).unwrap(), b"admin");
        // Plain UTF-8 password inside TLS 1.3 (no RC5).
        assert_eq!(packet::fixed(&login, 20).unwrap(), "p@ssword".as_bytes());
        assert_eq!(packet::fixed(&login, 36).unwrap(), b"ModernRealm");

        let mut redirect = [0_u8; 28];
        redirect[..2].copy_from_slice(&28_u16.to_le_bytes());
        redirect[2..4].copy_from_slice(&1055_u16.to_le_bytes());
        redirect[4..8].copy_from_slice(&0x1234_5678_u32.to_le_bytes());
        redirect[8..12].copy_from_slice(&0x9abc_def0_u32.to_le_bytes());
        redirect[12..21].copy_from_slice(b"127.0.0.1");
        write_plain(&mut tls, &redirect);

        let ack = read_plain(&mut tls);
        assert_eq!(ack.len(), 28);
        assert_eq!(packet::word(&ack, 2).unwrap(), 1052);
        assert_eq!(packet::dword(&ack, 4).unwrap(), 0x1234_5678);
        assert_eq!(packet::fixed(&ack, 12).unwrap(), b"res.dat");
    });

    let game_thread = thread::spawn(move || {
        let mut tls = accept_tls(&game_listener, ok_cfg);
        // Immediate 28-byte 1052 admission over TLS 1.3 (no DH/Blowfish/TQClient footer).
        let admission = read_plain(&mut tls);
        assert_eq!(admission.len(), 28);
        assert_eq!(packet::word(&admission, 2).unwrap(), 1052);
        assert_eq!(packet::dword(&admission, 4).unwrap(), 0x1234_5678);
        assert_eq!(packet::dword(&admission, 8).unwrap(), 0x9abc_def0);

        // Send 1006 with Arabic UTF-8 hero name and mate.
        let hero_name = "فارس".as_bytes();
        let mate_name = "نور".as_bytes();
        let mut user = vec![0_u8; 72];
        user[2..4].copy_from_slice(&1006_u16.to_le_bytes());
        user[4..8].copy_from_slice(&0x1234_5678_u32.to_le_bytes());
        user[8..12].copy_from_slice(&1003_u32.to_le_bytes());
        user[66] = 130;
        user[67] = 15;
        user[71] = 2;
        user.push(hero_name.len() as u8);
        user.extend_from_slice(hero_name);
        user.push(mate_name.len() as u8);
        user.extend_from_slice(mate_name);
        let len = user.len() as u16;
        user[..2].copy_from_slice(&len.to_le_bytes());
        write_plain(&mut tls, &user);

        for subtype in [74_u16, 75, 76, 77, 78, 97] {
            let req = read_plain(&mut tls);
            let mut action = packet::Action::decode(&req).unwrap();
            assert_eq!(action.subtype, subtype);
            if subtype == 74 {
                action.data = 1002;
                action.x = 438;
                action.y = 377;
                action.facing = 0;
            }
            write_plain(&mut tls, &action.encode());
        }
        let final_req = read_plain(&mut tls);
        assert_eq!(packet::Action::decode(&final_req).unwrap().subtype, 130);

        // Send 50 CPs (attribute 30) so broadcast (5 CPs) is allowed.
        let mut attr = vec![0_u8; 36];
        attr[..2].copy_from_slice(&36_u16.to_le_bytes());
        attr[2..4].copy_from_slice(&1017_u16.to_le_bytes());
        attr[4..8].copy_from_slice(&0x1234_5678_u32.to_le_bytes());
        attr[8..12].copy_from_slice(&1_u32.to_le_bytes());
        attr[12..16].copy_from_slice(&30_u32.to_le_bytes());
        attr[16..24].copy_from_slice(&50_u64.to_le_bytes());
        write_plain(&mut tls, &attr);

        // Send UTF-8 Arabic + emoji chat message.
        let chat = Talk {
            sender_lookface: 1003,
            channel: 2000,
            color: 0x00ff_ffff,
            sender: "صديق".into(),
            recipient: "ALLUSERS".into(),
            message: "مرحبا 👋🏽 🇪🇬".into(),
            trailer: Vec::new(),
        }
        .encode_with(TextEncoding::Utf8)
        .unwrap();
        write_plain(&mut tls, &chat);

        // Read outgoing UTF-8 chat from client (no TQClient footer).
        let out_chat = read_non_ping_plain(&mut tls);
        let decoded = Talk::decode_with(&out_chat, TextEncoding::Utf8).unwrap();
        assert_eq!(decoded.sender, "فارس");
        assert_eq!(decoded.message, "السلام عليكم ⚔️ 🇪🇬");

        // Read outgoing UTF-8 broadcast from client.
        let out_bc = read_non_ping_plain(&mut tls);
        assert_eq!(packet::word(&out_bc, 2).unwrap(), 2050);
        let bc_len = usize::from(out_bc[13]);
        assert_eq!(
            std::str::from_utf8(&out_bc[14..14 + bc_len]).unwrap(),
            "إعلان مهم 🔥"
        );
    });

    let tls = TlsConfig {
        ca_pem: Some(tls_fixture::CA_CERT.as_bytes().to_vec()),
        websocket: false,
    };
    let login = Login::modern(
        Endpoint::new("localhost", auth_port).unwrap(),
        Some(Endpoint::new("127.0.0.1", game_port).unwrap()),
        tls,
        "ModernRealm",
        "admin",
        "p@ssword",
    )
    .unwrap();
    let session = Session::start(login).unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut got_world = false;
    while Instant::now() < deadline {
        match session.events.recv_timeout(Duration::from_millis(100)) {
            Ok(Event::World(world)) => {
                assert_eq!(world.character.name, "فارس");
                assert_eq!(world.character.mate, "نور");
                got_world = true;
                break;
            }
            Ok(Event::Failed(err)) => panic!("Unexpected failure: {err}"),
            _ => {}
        }
    }
    assert!(got_world);
    session.world_ready();

    // Wait for incoming UTF-8 chat and CPs.
    let chat_deadline = Instant::now() + Duration::from_secs(5);
    let mut got_chat = false;
    while Instant::now() < chat_deadline {
        if let Some(snap) = session.status(None)
            && snap.attributes.get(&30).copied().unwrap_or(0) >= 5
            && snap
                .messages
                .iter()
                .any(|m| m.sender == "صديق" && m.text == "مرحبا 👋🏽 🇪🇬")
        {
            got_chat = true;
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert!(got_chat);

    session.send_chat(2000, "", "السلام عليكم ⚔️ 🇪🇬").unwrap();
    session.send_chat(2500, "", "إعلان مهم 🔥").unwrap();

    auth_thread.join().unwrap();
    game_thread.join().unwrap();
}

#[test]
fn modern_tls13_rejects_untrusted_ca_wrong_host_and_plaintext() {
    let tls_pinned = TlsConfig {
        ca_pem: Some(tls_fixture::CA_CERT.as_bytes().to_vec()),
        websocket: false,
    };

    // 1. Untrusted self-signed server cert.
    let untrusted_cfg = server_config(tls_fixture::UNTRUSTED_CERT, tls_fixture::UNTRUSTED_KEY);
    let l1 = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let p1 = l1.local_addr().unwrap().port();
    let t1 = thread::spawn(move || {
        let (mut s, _) = l1.accept().unwrap();
        let mut conn = rustls::ServerConnection::new(untrusted_cfg).unwrap();
        let _ = conn.complete_io(&mut s);
    });
    let s1 = Session::start(
        Login::modern(
            Endpoint::new("127.0.0.1", p1).unwrap(),
            None,
            tls_pinned.clone(),
            "R",
            "a",
            "b",
        )
        .unwrap(),
    )
    .unwrap();
    let mut failed1 = false;
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(Event::Failed(_)) = s1.events.recv_timeout(Duration::from_millis(50)) {
            failed1 = true;
            break;
        }
    }
    assert!(failed1, "Untrusted CA must be rejected");
    let _ = t1.join();

    // 2. Hostname/SAN mismatch (cert is for wrong.example.invalid, client connects to localhost).
    let wrong_cfg = server_config(tls_fixture::WRONG_CERT, tls_fixture::WRONG_KEY);
    let l2 = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let p2 = l2.local_addr().unwrap().port();
    let t2 = thread::spawn(move || {
        let (mut s, _) = l2.accept().unwrap();
        let mut conn = rustls::ServerConnection::new(wrong_cfg).unwrap();
        let _ = conn.complete_io(&mut s);
    });
    let s2 = Session::start(
        Login::modern(
            Endpoint::new("localhost", p2).unwrap(),
            None,
            tls_pinned.clone(),
            "R",
            "a",
            "b",
        )
        .unwrap(),
    )
    .unwrap();
    let mut failed2 = false;
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(Event::Failed(_)) = s2.events.recv_timeout(Duration::from_millis(50)) {
            failed2 = true;
            break;
        }
    }
    assert!(failed2, "SAN mismatch must be rejected");
    let _ = t2.join();

    // 3. Plaintext server (no TLS downgrade).
    let l3 = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let p3 = l3.local_addr().unwrap().port();
    let t3 = thread::spawn(move || {
        let (mut s, _) = l3.accept().unwrap();
        let _ = s.write_all(b"NOT_TLS_PLAINTEXT");
    });
    let s3 = Session::start(
        Login::modern(
            Endpoint::new("127.0.0.1", p3).unwrap(),
            None,
            tls_pinned,
            "R",
            "a",
            "b",
        )
        .unwrap(),
    )
    .unwrap();
    let mut failed3 = false;
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(Event::Failed(_)) = s3.events.recv_timeout(Duration::from_millis(50)) {
            failed3 = true;
            break;
        }
    }
    assert!(failed3, "Plaintext server must fail without downgrade");
    let _ = t3.join();

    // 4. Malformed / empty CA PEM rejected.
    assert!(
        crate::tls::client_config(&TlsConfig {
            ca_pem: Some(b"not a pem".to_vec()),
            websocket: false,
        })
        .is_err()
    );
}

#[test]
fn utf8_wire_codecs_roundtrip_and_legacy_stays_strict_gbk() {
    assert_eq!(Profile::Legacy.text_encoding(), TextEncoding::Gbk);
    assert_eq!(
        Profile::Modern(TlsConfig::default()).text_encoding(),
        TextEncoding::Utf8
    );

    // UTF-8 Talk + broadcast + dialog + NpcInfo + Friend + Guild + Team + UserInfo.
    let talk = Talk {
        sender_lookface: 0,
        channel: 2001,
        color: 0,
        sender: "فارس".into(),
        recipient: "نور".into(),
        message: "مرحبا 👋🏽 🇪🇬".into(),
        trailer: Vec::new(),
    };
    let wire_talk = talk.encode_with(TextEncoding::Utf8).unwrap();
    assert_eq!(
        Talk::decode_with(&wire_talk, TextEncoding::Utf8)
            .unwrap()
            .message,
        "مرحبا 👋🏽 🇪🇬"
    );
    // Legacy mode still rejects emoji.
    assert!(talk.encode().is_err());
    assert!(broadcast("🙂").is_err());
    assert!(broadcast_with("إعلان 🇪🇬", TextEncoding::Utf8).is_ok());

    let ans = dialog::answer_with(1, "تأكيد ✅", 64, TextEncoding::Utf8).unwrap();
    let msg = dialog::Message::decode_with(&ans, TextEncoding::Utf8).unwrap();
    assert_eq!(msg.strings, vec!["تأكيد ✅"]);

    let fp = FriendPacket::encode_with(77, 10, "فارس", TextEncoding::Utf8).unwrap();
    assert_eq!(
        FriendPacket::decode_with(&fp, TextEncoding::Utf8)
            .unwrap()
            .name,
        "فارس"
    );
    let tb = TradeBuddyPacket::encode_with(88, 0, "نور", TextEncoding::Utf8).unwrap();
    assert_eq!(
        TradeBuddyPacket::decode_with(&tb, TextEncoding::Utf8)
            .unwrap()
            .name,
        "نور"
    );
    let syn = SyndicatePacket::encode_with(1, 5, Some("نقابة_التوأم"), TextEncoding::Utf8).unwrap();
    assert_eq!(
        SyndicatePacket::decode_with(&syn, TextEncoding::Utf8)
            .unwrap()
            .name
            .as_deref(),
        Some("نقابة_التوأم")
    );

    // Invalid UTF-8 rejected in Utf8 mode.
    assert!(packet::decode_text(&[0xff, 0xfe], TextEncoding::Utf8).is_err());

    // TeamMemberPacket, Guild, NpcInfo, user_info UTF-8 decode.
    let mut team_bytes = vec![0_u8; 8 + 28];
    team_bytes[..2].copy_from_slice(&((8 + 28) as u16).to_le_bytes());
    team_bytes[2..4].copy_from_slice(&1026_u16.to_le_bytes());
    team_bytes[5] = 1;
    let tm_name = "فارس".as_bytes();
    team_bytes[8..8 + tm_name.len()].copy_from_slice(tm_name);
    assert_eq!(
        TeamMemberPacket::decode_with(&team_bytes, TextEncoding::Utf8)
            .unwrap()
            .members[0]
            .name,
        "فارس"
    );

    let mut guild_bytes = vec![0_u8; 37];
    guild_bytes[..2].copy_from_slice(&37_u16.to_le_bytes());
    guild_bytes[2..4].copy_from_slice(&1106_u16.to_le_bytes());
    guild_bytes[4..8].copy_from_slice(&1_u32.to_le_bytes());
    guild_bytes[21..21 + tm_name.len()].copy_from_slice(tm_name);
    assert_eq!(
        Guild::decode_with(&guild_bytes, TextEncoding::Utf8)
            .unwrap()
            .leader,
        "فارس"
    );

    let npc_name = "تاجر".as_bytes();
    let mut npc_bytes = vec![0_u8; 21 + npc_name.len()];
    let npc_len = npc_bytes.len() as u16;
    npc_bytes[..2].copy_from_slice(&npc_len.to_le_bytes());
    npc_bytes[2..4].copy_from_slice(&2030_u16.to_le_bytes());
    npc_bytes[4..8].copy_from_slice(&100_u32.to_le_bytes());
    npc_bytes[19] = 1;
    npc_bytes[20] = npc_name.len() as u8;
    npc_bytes[21..].copy_from_slice(npc_name);
    assert_eq!(
        NpcInfo::decode_with(&npc_bytes, TextEncoding::Utf8)
            .unwrap()
            .name
            .as_deref(),
        Some("تاجر")
    );

    let mut ui_bytes = vec![0_u8; 72];
    ui_bytes[2..4].copy_from_slice(&1006_u16.to_le_bytes());
    ui_bytes[4..8].copy_from_slice(&9_u32.to_le_bytes());
    ui_bytes[71] = 2;
    ui_bytes.push(tm_name.len() as u8);
    ui_bytes.extend_from_slice(tm_name);
    ui_bytes.push(0);
    let ui_len = ui_bytes.len() as u16;
    ui_bytes[..2].copy_from_slice(&ui_len.to_le_bytes());
    assert_eq!(
        user_info_with(&ui_bytes, TextEncoding::Utf8).unwrap().name,
        "فارس"
    );
}

fn ws_server_upgrade(stream: &mut (impl Read + Write), expected_path: &str) {
    let mut req = Vec::new();
    let mut byte = [0_u8; 1];
    while !req.ends_with(b"\r\n\r\n") {
        stream.read_exact(&mut byte).unwrap();
        req.push(byte[0]);
    }
    let req_str = std::str::from_utf8(&req).unwrap();
    assert!(
        req_str.starts_with(&format!("GET {expected_path} HTTP/1.1\r\n")),
        "Unexpected request line: {req_str}"
    );
    let key = req_str
        .lines()
        .find_map(|line| {
            let (name, val) = line.split_once(':')?;
            name.trim()
                .eq_ignore_ascii_case("sec-websocket-key")
                .then(|| val.trim().to_owned())
        })
        .unwrap();
    let accept = crate::websocket::accept_key(&key);
    let response = format!(
        "HTTP/1.1 101 Switching Protocols\r\n\
         Upgrade: websocket\r\n\
         Connection: Upgrade\r\n\
         Sec-WebSocket-Accept: {accept}\r\n\r\n"
    );
    stream.write_all(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}

fn ws_read_client_frame(stream: &mut impl Read) -> (u8, Vec<u8>) {
    let mut head = [0_u8; 2];
    stream.read_exact(&mut head).unwrap();
    let opcode = head[0] & 0x0f;
    assert_ne!(head[1] & 0x80, 0, "Client frame must be masked");
    let len7 = head[1] & 0x7f;
    let len = if len7 <= 125 {
        usize::from(len7)
    } else {
        let mut ext = [0_u8; 2];
        stream.read_exact(&mut ext).unwrap();
        u16::from_be_bytes(ext) as usize
    };
    let mut mask = [0_u8; 4];
    stream.read_exact(&mut mask).unwrap();
    let mut payload = vec![0_u8; len];
    stream.read_exact(&mut payload).unwrap();
    for (i, b) in payload.iter_mut().enumerate() {
        *b ^= mask[i & 3];
    }
    (opcode, payload)
}

fn ws_read_binary_non_ping(stream: &mut impl Read) -> Vec<u8> {
    loop {
        let (opcode, payload) = ws_read_client_frame(stream);
        assert_eq!(opcode, 0x2);
        if packet::word(&payload, 2).ok() == Some(1009)
            && crate::items::Action::decode(&payload).is_ok_and(|a| a.kind == 27)
        {
            continue;
        }
        return payload;
    }
}

fn ws_write_server_frame(stream: &mut impl Write, opcode: u8, payload: &[u8]) {
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.push(0x80 | (opcode & 0x0f));
    if payload.len() <= 125 {
        frame.push(payload.len() as u8);
    } else {
        frame.push(126);
        frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    }
    frame.extend_from_slice(payload);
    stream.write_all(&frame).unwrap();
    stream.flush().unwrap();
}

#[test]
fn modern_websocket_over_tls13_end_to_end_session_and_ping_pong() {
    let ok_cfg = server_config(tls_fixture::OK_CERT, tls_fixture::OK_KEY);
    let auth_listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let game_listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let auth_port = auth_listener.local_addr().unwrap().port();
    let game_port = game_listener.local_addr().unwrap().port();

    let auth_cfg = ok_cfg.clone();
    let auth_thread = thread::spawn(move || {
        let mut tls = accept_tls(&auth_listener, auth_cfg);
        ws_server_upgrade(&mut tls, "/auth");

        let (op, login) = ws_read_client_frame(&mut tls);
        assert_eq!(op, 0x2);
        assert_eq!(packet::word(&login, 2).unwrap(), 1051);
        assert_eq!(packet::fixed(&login, 20).unwrap(), b"p@ssword");

        let mut redirect = [0_u8; 28];
        redirect[..2].copy_from_slice(&28_u16.to_le_bytes());
        redirect[2..4].copy_from_slice(&1055_u16.to_le_bytes());
        redirect[4..8].copy_from_slice(&0x1234_5678_u32.to_le_bytes());
        redirect[8..12].copy_from_slice(&0x9abc_def0_u32.to_le_bytes());
        redirect[12..21].copy_from_slice(b"127.0.0.1");
        ws_write_server_frame(&mut tls, 0x2, &redirect);

        let (op, ack) = ws_read_client_frame(&mut tls);
        assert_eq!(op, 0x2);
        assert_eq!(packet::word(&ack, 2).unwrap(), 1052);
    });

    let game_thread = thread::spawn(move || {
        let mut tls = accept_tls(&game_listener, ok_cfg);
        ws_server_upgrade(&mut tls, "/game");

        let (op, admission) = ws_read_client_frame(&mut tls);
        assert_eq!(op, 0x2);
        assert_eq!(packet::word(&admission, 2).unwrap(), 1052);

        let hero_name = "فارس".as_bytes();
        let mut user = vec![0_u8; 72];
        user[2..4].copy_from_slice(&1006_u16.to_le_bytes());
        user[4..8].copy_from_slice(&0x1234_5678_u32.to_le_bytes());
        user[8..12].copy_from_slice(&1003_u32.to_le_bytes());
        user[66] = 130;
        user[67] = 15;
        user[71] = 2;
        user.push(hero_name.len() as u8);
        user.extend_from_slice(hero_name);
        user.push(0);
        let len = user.len() as u16;
        user[..2].copy_from_slice(&len.to_le_bytes());
        ws_write_server_frame(&mut tls, 0x2, &user);

        for subtype in [74_u16, 75, 76, 77, 78, 97] {
            let req = ws_read_binary_non_ping(&mut tls);
            let mut action = packet::Action::decode(&req).unwrap();
            assert_eq!(action.subtype, subtype);
            if subtype == 74 {
                action.data = 1002;
                action.x = 438;
                action.y = 377;
                action.facing = 0;
            }
            ws_write_server_frame(&mut tls, 0x2, &action.encode());
        }
        let final_req = ws_read_binary_non_ping(&mut tls);
        assert_eq!(packet::Action::decode(&final_req).unwrap().subtype, 130);

        // Send a WebSocket Ping and then UTF-8 Arabic+emoji chat.
        ws_write_server_frame(&mut tls, 0x9, b"hb");
        let chat = Talk {
            sender_lookface: 1003,
            channel: 2000,
            color: 0x00ff_ffff,
            sender: "صديق".into(),
            recipient: "ALLUSERS".into(),
            message: "مرحبا 👋🏽 🇪🇬".into(),
            trailer: Vec::new(),
        }
        .encode_with(TextEncoding::Utf8)
        .unwrap();
        ws_write_server_frame(&mut tls, 0x2, &chat);

        let (pong_op, pong_payload) = loop {
            let (op, payload) = ws_read_client_frame(&mut tls);
            if op == 0x2
                && packet::word(&payload, 2).ok() == Some(1009)
                && crate::items::Action::decode(&payload).is_ok_and(|a| a.kind == 27)
            {
                continue;
            }
            break (op, payload);
        };
        assert_eq!(pong_op, 0xA);
        assert_eq!(pong_payload, b"hb");

        let out_chat = ws_read_binary_non_ping(&mut tls);
        let decoded = Talk::decode_with(&out_chat, TextEncoding::Utf8).unwrap();
        assert_eq!(decoded.message, "السلام عليكم ⚔️ 🇪🇬");
    });

    let tls = TlsConfig {
        ca_pem: Some(tls_fixture::CA_CERT.as_bytes().to_vec()),
        websocket: true,
    };
    let login = Login::modern(
        Endpoint::new("localhost/auth", auth_port).unwrap(),
        Some(Endpoint::new("127.0.0.1/game", game_port).unwrap()),
        tls,
        "ModernRealm",
        "admin",
        "p@ssword",
    )
    .unwrap();
    assert!(login.profile.is_websocket());
    let session = Session::start(login).unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut got_world = false;
    while Instant::now() < deadline {
        match session.events.recv_timeout(Duration::from_millis(100)) {
            Ok(Event::World(world)) => {
                assert_eq!(world.character.name, "فارس");
                got_world = true;
                break;
            }
            Ok(Event::Failed(err)) => panic!("Unexpected failure: {err}"),
            _ => {}
        }
    }
    assert!(got_world);
    session.world_ready();

    let chat_deadline = Instant::now() + Duration::from_secs(5);
    let mut got_chat = false;
    while Instant::now() < chat_deadline {
        if let Some(snap) = session.status(None)
            && snap
                .messages
                .iter()
                .any(|m| m.sender == "صديق" && m.text == "مرحبا 👋🏽 🇪🇬")
        {
            got_chat = true;
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert!(got_chat);

    session.send_chat(2000, "", "السلام عليكم ⚔️ 🇪🇬").unwrap();

    auth_thread.join().unwrap();
    game_thread.join().unwrap();

    // Negative test: --websocket against a raw non-HTTP TLS 1.3 server fails cleanly.
    let raw_cfg = server_config(tls_fixture::OK_CERT, tls_fixture::OK_KEY);
    let raw_listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let raw_port = raw_listener.local_addr().unwrap().port();
    let raw_thread = thread::spawn(move || {
        let mut tls = accept_tls(&raw_listener, raw_cfg);
        let _ = tls.write_all(b"NOT_HTTP_101\r\n\r\n");
        let _ = tls.flush();
    });
    let s_bad = Session::start(
        Login::modern(
            Endpoint::new("127.0.0.1", raw_port).unwrap(),
            None,
            TlsConfig {
                ca_pem: Some(tls_fixture::CA_CERT.as_bytes().to_vec()),
                websocket: true,
            },
            "R",
            "a",
            "b",
        )
        .unwrap(),
    )
    .unwrap();
    let mut failed = false;
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(Event::Failed(_)) = s_bad.events.recv_timeout(Duration::from_millis(50)) {
            failed = true;
            break;
        }
    }
    assert!(failed, "Non-WebSocket server must fail in WebSocket mode");
    let _ = raw_thread.join();
}
