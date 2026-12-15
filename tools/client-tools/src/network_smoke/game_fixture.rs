use super::*;
pub(super) fn fixture_game(
    listener: TcpListener,
    seed: Blowfish,
    vector: Value,
    case: &'static str,
) -> Result<()> {
    let bad_footer = case == "bad-footer";
    let mut stream = accept(listener)?;
    let greeting = unhex(
        vector["directions"][0]["bootstrapWireHex"]
            .as_str()
            .ok_or("Missing oracle greeting")?,
    )?;
    for chunk in greeting.chunks(7) {
        stream.write_all(chunk)?;
    }
    let mut bootstrap = crypto::bootstrap(&seed)?;
    let mut head = [0; 11];
    stream.read_exact(&mut head)?;
    bootstrap.decrypt(&mut head);
    let length = packet::dword(&head, 7)? as usize;
    if !(12..=1024).contains(&length) {
        return Err("Invalid fixture client exchange length".into());
    }
    let mut reply = vec![0; length + 7];
    reply[..11].copy_from_slice(&head);
    stream.read_exact(&mut reply[11..])?;
    bootstrap.decrypt(&mut reply[11..]);
    let junk = packet::dword(&reply, 11)? as usize;
    let public_offset = 15 + junk;
    let public_size = packet::dword(&reply, public_offset)? as usize;
    let public = reply
        .get(public_offset + 4..public_offset + 4 + public_size)
        .ok_or("Invalid fixture public field")?;
    if reply.get(public_offset + 4 + public_size..) != Some(b"TQClient".as_slice()) {
        return Err("Fixture client reply marker mismatch".into());
    }
    let public = BigUint::parse_bytes(public, 16).ok_or("Invalid client DH value")?;
    let prime = BigUint::parse_bytes(vector["primeHex"].as_str().unwrap().as_bytes(), 16).unwrap();
    let private =
        BigUint::parse_bytes(vector["serverPrivateHex"].as_str().unwrap().as_bytes(), 16).unwrap();
    let secret = public.modpow(&private, &prime).to_bytes_be();
    let mut key = vec![0; 64];
    key[..secret.len()].copy_from_slice(&secret);
    let mut rx = context(
        &seed,
        &key,
        &unhex(vector["directions"][1]["ivHex"].as_str().unwrap())?,
    )?;
    let mut tx = context(
        &seed,
        &key,
        &unhex(vector["directions"][0]["ivHex"].as_str().unwrap())?,
    )?;
    key.fill(0);
    let mut admission = vec![0; 36];
    stream.read_exact(&mut admission)?;
    rx.decrypt(&mut admission);
    packet::frame(&admission, b"TQClient")?.ok_or("Incomplete admission")?;
    packet::sized(&admission[..28], 1052, 28)?;
    if packet::dword(&admission, 4)? != 0x12345678
        || packet::dword(&admission, 8)? != 0x90abcdef
        || packet::word(&admission, 12)? != 123
    {
        return Err("Negotiated admission fields mismatch".into());
    }
    if case == "creation" {
        let mut message = registration_reply("NEW_ROLE", 2101);
        message.extend_from_slice(b"TQServer");
        tx.encrypt(&mut message);
        stream.write_all(&message)?;
        for (name, reply) in [
            ("TakenName", "That name is already in use."),
            ("NewArcher", "ANSWER_OK"),
        ] {
            let request = client_packet(&mut stream, &mut rx)?;
            packet::sized(&request, 1001, 60)?;
            if request.len() != 60
                || packet::fixed(&request, 4)? != b"fixture"
                || packet::fixed(&request, 20)? != name.as_bytes()
                || packet::fixed(&request, 36)? != b"vector"
                || packet::word(&request, 52)? != 2002
                || packet::word(&request, 54)? != 40
                || packet::dword(&request, 56)? != 0x12345678
            {
                return Err("Incorrect native creation fields/credential transform".into());
            }
            let mut message = registration_reply(reply, 2100);
            message.extend_from_slice(b"TQServer");
            tx.encrypt(&mut message);
            for chunk in message.chunks(3) {
                stream.write_all(chunk)?;
            }
        }
        if stream.read(&mut [0; 1])? != 0 {
            return Err("Creation stream was not closed before fresh admission".into());
        }
        return Ok(());
    }
    let mut outgoing = unhex(vector["directions"][0]["packetsHex"][0].as_str().unwrap())?;
    if case == "creation-entry" {
        outgoing[8..12].copy_from_slice(&2002_u32.to_le_bytes());
        outgoing[66] = 1;
        outgoing[67] = 40;
        outgoing.truncate(72);
        outgoing[71] = 2;
        outgoing.push(9);
        outgoing.extend_from_slice(b"NewArcher");
        outgoing.push(0);
        let length = outgoing.len() as u16;
        outgoing[..2].copy_from_slice(&length.to_le_bytes());
    }
    outgoing.extend_from_slice(if bad_footer { b"BadFootr" } else { b"TQServer" });
    if !bad_footer && case != "creation" {
        let mut acknowledgement = registration_reply("ANSWER_OK", 2101);
        acknowledgement.extend_from_slice(b"TQServer");
        acknowledgement.extend_from_slice(&outgoing);
        outgoing = acknowledgement;
    }
    let mut walk = unhex(vector["directions"][0]["packetsHex"][1].as_str().unwrap())?;
    walk.extend_from_slice(b"TQServer");
    if !bad_footer {
        outgoing.extend_from_slice(&walk);
        // Other-player equipment cannot replace our initial inventory. An
        // update for the same item ID replaces its earlier add record.
        for (identity, kind, slot, mode) in [
            (90_u32, 500329_u32, 4, 4),
            (91, 420239, 4, 1),
            (91, 480339, 4, 3),
            (92, 420339, 5, 1),
        ] {
            let mut item = vec![0; 44];
            item[..2].copy_from_slice(&44_u16.to_le_bytes());
            item[2..4].copy_from_slice(&1008_u16.to_le_bytes());
            item[4..8].copy_from_slice(&identity.to_le_bytes());
            item[8..12].copy_from_slice(&kind.to_le_bytes());
            item[16] = mode;
            item[18] = slot;
            item[40..42].copy_from_slice(&3_u16.to_le_bytes());
            item.extend_from_slice(b"TQServer");
            outgoing.extend_from_slice(&item);
        }
    }
    if !bad_footer {
        for (identity, x) in [(968_u32, 437_u16), (968, 438), (969, 439)] {
            let mut npc = vec![0; 25];
            npc[..2].copy_from_slice(&25_u16.to_le_bytes());
            npc[2..4].copy_from_slice(&2030_u16.to_le_bytes());
            npc[4..8].copy_from_slice(&identity.to_le_bytes());
            npc[8..10].copy_from_slice(&x.to_le_bytes());
            npc[10..12].copy_from_slice(&378_u16.to_le_bytes());
            npc[12..14].copy_from_slice(&76_u16.to_le_bytes());
            npc[19] = 1;
            npc[20] = 4;
            npc[21..].copy_from_slice(b"Shop");
            npc.extend_from_slice(b"TQServer");
            outgoing.extend_from_slice(&npc);
        }
        let mut remove = packet::Action {
            timestamp: 0,
            identity: 969,
            data: 0,
            x: 0,
            y: 0,
            facing: 0,
            subtype: 132,
        }
        .encode();
        remove.extend_from_slice(b"TQServer");
        outgoing.extend_from_slice(&remove);
    }
    tx.encrypt(&mut outgoing);
    for chunk in outgoing.chunks(3) {
        stream.write_all(chunk)?;
    }
    if !bad_footer {
        for subtype in [74, 75, 76, 77, 78, 97, 130] {
            let mut incoming = [0; 32];
            stream.read_exact(&mut incoming)?;
            rx.decrypt(&mut incoming);
            packet::frame(&incoming, b"TQClient")?.ok_or("Incomplete entry action")?;
            let request = packet::Action::decode(&incoming[..24])?;
            if request.identity != 0x12345678
                || request.subtype != subtype
                || request.data != 0
                || request.x != 0
                || request.y != 0
                || request.facing != 0
            {
                return Err("Incorrect native entry action/continuous encryption state".into());
            }
            if subtype == 130 {
                break;
            }
            let mut reply = packet::Action {
                data: if subtype == 74 { 1002 } else { 0 },
                x: if subtype == 74 { 430 } else { 0 },
                y: if subtype == 74 { 378 } else { 0 },
                ..request
            }
            .encode();
            reply.extend_from_slice(b"TQServer");
            tx.encrypt(&mut reply);
            for chunk in reply.chunks(3) {
                stream.write_all(chunk)?;
            }
        }
    }
    if !bad_footer {
        let mut time = vec![0; 36];
        time[0] = 36;
        time[2..4].copy_from_slice(&1033_u16.to_le_bytes());
        for (offset, value) in [
            (8, 126_u32),
            (12, 11),
            (16, 338),
            (20, 5),
            (24, 3),
            (28, 45),
            (32, 59),
        ] {
            time[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        if case != "success" {
            // Regression: account clock survives when the game sends none.
            time.extend_from_slice(b"TQServer");
            tx.encrypt(&mut time);
            for chunk in time.chunks(3) {
                stream.write_all(chunk)?;
            }
        }
        let walk = gameplay_packet(&mut stream, &mut rx, &mut tx)?;
        packet::sized(&walk, 1005, 12)?;
        if walk.len() != 12 || walk[8] != 6 || walk[9] != 0 {
            return Err("Wrong native walk direction/mode".into());
        }
        let mut correction = packet::Action {
            timestamp: 7,
            identity: 0x12345678,
            data: 0,
            x: 430,
            y: 378,
            facing: 3,
            subtype: 108,
        }
        .encode();
        correction.extend_from_slice(b"TQServer");
        tx.encrypt(&mut correction);
        stream.write_all(&correction[..2])?;
        thread::sleep(Duration::from_millis(25));
        stream.write_all(&correction[2..])?;
        let ack = packet::Action::decode(&gameplay_packet(&mut stream, &mut rx, &mut tx)?)?;
        if ack.subtype != 138
            || ack.data != 430 | (378 << 16)
            || ack.x != 0
            || ack.y != 0
            || ack.facing != 6
        {
            return Err("Wrong native correction acknowledgement".into());
        }
        let jump = gameplay_packet(&mut stream, &mut rx, &mut tx)?;
        let action = packet::Action::decode(&jump)?;
        if action.subtype != 133
            || action.data != 432 | (378 << 16)
            || action.x != 430
            || action.y != 378
        {
            return Err("Wrong native jump origin/destination".into());
        }
        let mut echo = jump;
        echo.extend_from_slice(b"TQServer");
        tx.encrypt(&mut echo);
        stream.write_all(&echo)?;
    }
    if !bad_footer {
        let mut arrivals = Vec::new();
        for direction in [6, 2, 6, 2] {
            let walk = gameplay_packet(&mut stream, &mut rx, &mut tx)?;
            packet::sized(&walk, 1005, 12)?;
            if walk[8] != direction || walk[9] != 1 {
                return Err("Steady walk fixture received the wrong direction/mode".into());
            }
            arrivals.push(Instant::now());
        }
        let gaps: Vec<_> = arrivals
            .windows(2)
            .map(|pair| pair[1].duration_since(pair[0]).as_millis())
            .collect();
        eprintln!("Steady walk wire intervals (200ms clips): {gaps:?} ms");
        if gaps.iter().any(|gap| *gap < 100 || *gap > 350) {
            return Err("Socket polling disrupted steady movement cadence".into());
        }
        let contact = gameplay_packet(&mut stream, &mut rx, &mut tx)?;
        if contact != sandbox_net::dialog::contact(968)? {
            return Err("Wrong native NPC contact packet".into());
        }
        let mut page = Vec::new();
        for (kind, link, text, id) in [
            (1, 255, "Hello~traveler", 0),
            (2, 7, "Continue", 0),
            (3, 7, "Name", 12),
            (100, 255, "", 0),
        ] {
            let mut bytes = sandbox_net::dialog::answer(link, text, 127)?;
            bytes[11] = kind;
            bytes[8..10].copy_from_slice(&u16::to_le_bytes(id));
            bytes.extend_from_slice(b"TQServer");
            page.extend(bytes);
        }
        tx.encrypt(&mut page);
        for chunk in page.chunks(3) {
            stream.write_all(chunk)?;
        }
        let walk = gameplay_packet(&mut stream, &mut rx, &mut tx)?;
        packet::sized(&walk, 1005, 12)?;
        if walk[8] != 6 {
            return Err("World movement was blocked by an open NPC page".into());
        }
        let answer =
            sandbox_net::dialog::Message::decode(&gameplay_packet(&mut stream, &mut rx, &mut tx)?)?;
        if answer.kind != 101 || answer.link != 7 || answer.strings != ["sample"] {
            return Err("Wrong native NPC input/choice reply".into());
        }
        let mut page = Vec::new();
        for (kind, text) in [(1, "Next page"), (100, "")] {
            let mut bytes = sandbox_net::dialog::answer(255, text, 127)?;
            bytes[11] = kind;
            bytes.extend_from_slice(b"TQServer");
            page.extend(bytes);
        }
        tx.encrypt(&mut page);
        stream.write_all(&page)?;
        if gameplay_packet(&mut stream, &mut rx, &mut tx)?
            != sandbox_net::dialog::answer(255, "", 0)?
        {
            return Err("Wrong NPC cancellation".into());
        }
        let portal = packet::Action::decode(&gameplay_packet(&mut stream, &mut rx, &mut tx)?)?;
        if portal.subtype != 85
            || portal.data != 433 | (378 << 16)
            || portal.x != 433
            || portal.y != 378
        {
            return Err("Portal must contain entrance and actor coordinates".into());
        }
        let mut transfer = packet::Action {
            timestamp: 8,
            identity: 0x12345678,
            data: 1006,
            x: 20,
            y: 21,
            facing: 6,
            subtype: 86,
        }
        .encode();
        transfer.extend_from_slice(b"TQServer");
        tx.encrypt(&mut transfer);
        for chunk in transfer.chunks(3) {
            stream.write_all(chunk)?;
        }
    }
    if stream.read(&mut [0; 1])? != 0 {
        return Err("Dropped session did not close the game socket".into());
    }
    Ok(())
}
