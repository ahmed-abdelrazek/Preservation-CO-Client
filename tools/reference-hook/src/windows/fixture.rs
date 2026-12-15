use super::*;
// An owned synthetic process tests actual remote loading/import patching and
// byte-exact streams without game assets, account credentials or legacy services.
pub(super) fn smoke(exe: &Path, dll: &Path) -> Result<()> {
    let first = std::net::TcpListener::bind(("127.0.0.1", 9958))?;
    let second = std::net::TcpListener::bind(("127.0.0.1", 5816))?;
    let (_, bytes) = locked(exe, None)?;
    let mut child = Command::new(exe)
        .arg("--fixture")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let result = (|| {
        let (count, address, wire_address) =
            install(&mut child, dll, &[(exe.to_owned(), bytes)], true)?;
        let mut written = 0;
        unsafe {
            check(
                WriteProcessMemory(
                    child.as_raw_handle(),
                    wire_address as *mut c_void,
                    1u32.to_le_bytes().as_ptr().cast(),
                    4,
                    &mut written,
                ) != 0
                    && written == 4,
                "Enable fixture wire capture",
            )?;
        }
        let mut input = child.stdin.take().ok_or("Missing fixture gate")?;
        input.write_all(b"go\n")?;
        for listener in [first, second] {
            listener.set_nonblocking(true)?;
            let start = Instant::now();
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            && start.elapsed() < Duration::from_secs(10) =>
                    {
                        std::thread::sleep(Duration::from_millis(20))
                    }
                    Err(e) => return Err(e.into()),
                }
            };
            stream.set_read_timeout(Some(Duration::from_secs(5)))?;
            stream.set_write_timeout(Some(Duration::from_secs(5)))?;
            let mut data = [0; 16];
            stream.read_exact(&mut data)?;
            if data != *b"unchanged-stream" {
                return Err("Fixture bytes changed".into());
            }
            stream.write_all(&data)?;
        }
        let deadline = Instant::now();
        let counters = loop {
            let counters = snapshot(&child, address)?;
            if counters[10] == 16 && counters[13] == 1 {
                break counters;
            }
            if deadline.elapsed() > Duration::from_secs(3) {
                return Err("Trace counters did not complete".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        if counters[2] != 1 || counters[6] != 16 {
            return Err("Game-only trace counters incorrect".into());
        }
        let mut journal = [0; 16];
        read_remote(&child, wire_address, &mut journal)?;
        let used = u32::from_le_bytes(journal[4..8].try_into()?) as usize;
        if used > reference_hook::wire::CAPACITY
            || u32::from_le_bytes(journal[8..12].try_into()?) != 0
        {
            return Err("Game-only wire fixture incorrect".into());
        }
        let mut saved = vec![0; used];
        read_remote(&child, wire_address + 16, &mut saved)?;
        let mut cursor = 0;
        let mut sent = Vec::new();
        let mut received = Vec::new();
        let mut connects = 0;
        let mut closes = 0;
        while cursor < saved.len() {
            let header = saved
                .get(cursor..cursor + 16)
                .ok_or("Truncated fixture event")?;
            let kind = u32::from_le_bytes(header[..4].try_into()?);
            let length = u32::from_le_bytes(header[12..16].try_into()?) as usize;
            cursor += 16;
            let payload = saved
                .get(cursor..cursor + length)
                .ok_or("Truncated fixture payload")?;
            cursor += length;
            match kind {
                1 => sent.extend_from_slice(payload),
                2 => received.extend_from_slice(payload),
                3 if length == 0 => connects += 1,
                4 if length == 0 => closes += 1,
                _ => return Err("Invalid fixture event".into()),
            }
        }
        if sent != b"unchanged-stream"
            || received != b"unchanged-stream"
            || connects != 1
            || closes != 1
        {
            return Err("Game journal changed payloads or included account traffic".into());
        }
        input.write_all(b"done\n")?;
        drop(input);
        let start = Instant::now();
        loop {
            if let Some(status) = child.try_wait()? {
                if !status.success() {
                    return Err("Fixture failed".into());
                }
                break;
            }
            if start.elapsed() > Duration::from_secs(10) {
                return Err("Fixture exit timeout".into());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        println!("PASS: {count} real IAT slots; account routing, game pass-through, game-only counters, unchanged payloads and source addresses.");
        Ok(())
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

pub(super) fn fixture() -> Result<()> {
    #[link(name = "ws2_32")]
    extern "system" {
        fn WSAStartup(version: u16, data: *mut u8) -> i32;
        fn socket(family: i32, kind: i32, protocol: i32) -> usize;
        fn connect(socket: usize, address: *const u8, length: i32) -> i32;
        fn send(socket: usize, bytes: *const u8, length: i32, flags: i32) -> i32;
        fn recv(socket: usize, bytes: *mut u8, length: i32, flags: i32) -> i32;
        fn closesocket(socket: usize) -> i32;
        fn WSACleanup() -> i32;
        fn WSAGetLastError() -> i32;
    }
    let mut gate = String::new();
    std::io::stdin().read_line(&mut gate)?;
    if gate != "go\n" {
        return Err("Fixture gate missing".into());
    }
    unsafe {
        let mut data = [0; 512];
        if WSAStartup(0x202, data.as_mut_ptr()) != 0 {
            return Err("WSAStartup failed".into());
        }
        for port in [9958u16, 5816] {
            let socket = socket(2, 1, 6);
            if socket == usize::MAX {
                WSACleanup();
                return Err("Socket failed".into());
            }
            let result = (|| {
                let mut address = [0; 16];
                address[..2].copy_from_slice(&2u16.to_le_bytes());
                address[2..4].copy_from_slice(&port.to_be_bytes());
                address[4..8].copy_from_slice(if port == 9958 {
                    &[192, 0, 2, 1]
                } else {
                    &[127, 0, 0, 1]
                });
                let original = address;
                if connect(socket, address.as_ptr(), 16) != 0 || address != original {
                    return Err("Routed connect/address preservation failed".into());
                }
                let bytes = b"unchanged-stream";
                let mut sent = 0;
                while sent < bytes.len() {
                    let n = send(
                        socket,
                        bytes[sent..].as_ptr(),
                        (bytes.len() - sent) as i32,
                        0,
                    );
                    if n <= 0 {
                        return Err("Fixture send failed".into());
                    }
                    sent += n as usize;
                }
                let mut reply = [0; 16];
                // Peek bytes must not be double-counted as consumed traffic.
                if recv(socket, reply.as_mut_ptr(), 1, 2) != 1 {
                    return Err("Fixture peek failed".into());
                }
                let mut read = 0;
                while read < reply.len() {
                    let n = recv(
                        socket,
                        reply[read..].as_mut_ptr(),
                        (reply.len() - read) as i32,
                        0,
                    );
                    if n <= 0 {
                        return Err("Fixture recv failed".into());
                    }
                    read += n as usize;
                }
                if &reply != bytes {
                    return Err("Fixture reply changed".into());
                }
                Ok(())
            })();
            closesocket(socket);
            if result.is_err() {
                WSACleanup();
                return result;
            }
        }
        if send(usize::MAX, b"x".as_ptr(), 1, 0) != -1 || WSAGetLastError() != 10038 {
            WSACleanup();
            return Err("Winsock error was not preserved".into());
        }
        WSACleanup();
    }
    gate.clear();
    std::io::stdin().read_line(&mut gate)?;
    if gate != "done\n" {
        return Err("Fixture completion gate missing".into());
    }
    Ok(())
}
