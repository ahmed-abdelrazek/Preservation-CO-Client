use super::*;
#[test]
fn host_game_rejects_other_peers_and_custom_endpoints() {
    assert!(accepts(HOST.into(), Some(HOST)));
    assert!(!accepts(Ipv4Addr::new(10, 50, 65, 2).into(), Some(HOST)));
    assert!(!accepts(Ipv4Addr::LOCALHOST.into(), Some(HOST)));
    assert!(host_game(&[OsString::from("10.50.65.2")]).is_err());
}
#[test]
fn capture_is_enabled_only_by_an_explicit_one() {
    assert!(capture_enabled(Some("1")));
    for value in [None, Some("0"), Some(""), Some("false"), Some("true")] {
        assert!(!capture_enabled(value));
    }
}
fn pair() -> (TcpStream, TcpStream) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let server = listener.accept().unwrap().0;
    for stream in [&client, &server] {
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream
            .set_write_timeout(Some(Duration::from_secs(3)))
            .unwrap();
    }
    (client, server)
}
#[test]
fn relay_waits_for_delayed_client_reply_on_inherited_nonblocking_socket() {
    let (mut client, accepted) = pair();
    let (backend, mut server) = pair();
    // Reproduce Windows accept semantics on all test platforms.
    accepted.set_nonblocking(true).unwrap();
    configure_stream(&accepted).unwrap();
    configure_stream(&backend).unwrap();
    let input = accepted.try_clone().unwrap();
    let output = backend.try_clone().unwrap();
    let upload = thread::spawn(move || pump(input, output, None));
    let download = thread::spawn(move || pump(backend, accepted, None));
    server.write_all(b"hello").unwrap();
    let mut greeting = [0; 5];
    client.read_exact(&mut greeting).unwrap();
    assert_eq!(&greeting, b"hello");
    thread::sleep(Duration::from_millis(100));
    client.write_all(b"reply").unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    let mut reply = Vec::new();
    server.read_to_end(&mut reply).unwrap();
    assert_eq!(reply, b"reply");
    server.shutdown(Shutdown::Write).unwrap();
    assert_eq!(upload.join().unwrap().unwrap(), 5);
    assert_eq!(download.join().unwrap().unwrap(), 5);
}

#[test]
fn account_calendar_prelude_preserves_cipher_redirect_and_existing_clock() {
    for existing in [false, true] {
        let (mut sender, input) = pair();
        let (mut receiver, output) = pair();
        let mut redirect = vec![0; 32];
        redirect[0] = 32;
        redirect[2..4].copy_from_slice(&1055_u16.to_le_bytes());
        redirect[4..8].copy_from_slice(&7_u32.to_le_bytes());
        redirect[8..12].copy_from_slice(&99_u32.to_le_bytes());
        let mut native = if existing {
            sandbox_net::telemetry::encode_unix(86400).unwrap()
        } else {
            Vec::new()
        };
        native.extend_from_slice(&redirect);
        AccountCipher::new(false).apply(&mut native);
        sender.write_all(&native).unwrap();
        sender.shutdown(Shutdown::Write).unwrap();
        let worker = thread::spawn(move || account_clock_pump(input, output, || Ok(0)).unwrap());
        let mut reply = Vec::new();
        receiver.read_to_end(&mut reply).unwrap();
        worker.join().unwrap();
        AccountCipher::new(false).inverse(&mut reply);
        assert_eq!(&reply[36..], redirect);
        let mut telemetry = sandbox_net::telemetry::Telemetry::default();
        let now = Instant::now();
        telemetry.time(&reply[..36], now).unwrap();
        assert_eq!(
            telemetry.snapshot().calendar(now).unwrap().day,
            if existing { 2 } else { 1 }
        );
    }
}
#[test]
fn relay_forwards_complete_stream_while_bounding_private_capture() {
    let path = std::env::temp_dir().join(format!(
        "relay-capture-{}-{}.bin",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    let (mut client, input) = pair();
    let (output, mut receiver) = pair();
    let worker = thread::spawn(move || pump(input, output, Some(file)).unwrap());
    let payload = (0..20000).map(|n| (n % 251) as u8).collect::<Vec<_>>();
    client.write_all(&payload).unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    let mut received = Vec::new();
    receiver.read_to_end(&mut received).unwrap();
    assert_eq!(worker.join().unwrap(), 20000);
    assert_eq!(received, payload);
    assert_eq!(std::fs::read(&path).unwrap(), payload[..16384]);
    std::fs::remove_file(path).unwrap();
}
