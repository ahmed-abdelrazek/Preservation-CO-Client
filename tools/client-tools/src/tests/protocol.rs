use super::*;
#[test]
fn malformed_lengths_and_events_are_rejected() {
    assert!(field(&mut &b"\xff\xff\xff\xff"[..], 128).is_err());
    assert!(journal(b"COWIRE01x").is_err());
    let mut bad = b"COWIRE01".to_vec();
    bad.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0]);
    assert!(journal(&bad).is_err());
    for length in 0..24 {
        assert!(journal(&bad[..length]).is_err() || length == 8);
    }
}
#[test]
fn journal_keeps_direction_and_recycled_sockets_separate() {
    let mut bytes = b"COWIRE01".to_vec();
    for (kind, payload) in [
        (3, &b""[..]),
        (2, &b"abc"[..]),
        (1, &b"de"[..]),
        (4, &b""[..]),
        (3, &b""[..]),
        (2, &b"f"[..]),
    ] {
        for word in [kind, 0, 8, payload.len() as u32] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        bytes.extend_from_slice(payload);
    }
    let sessions = journal(&bytes).unwrap();
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0].1, b"de");
    assert_eq!(sessions[0].2, b"abc");
    assert_eq!(sessions[1].2, b"f");
}
#[test]
fn framing_handles_all_prefixes_coalescing_bounds_and_direction() {
    let packet = b"\x06\x00\xcd\xabhiTQClient";
    for end in 0..packet.len() {
        assert!(frame(&packet[..end], b"TQClient").unwrap().is_none());
    }
    let mut coalesced = packet.to_vec();
    coalesced.extend_from_slice(packet);
    let first = frame(&coalesced, b"TQClient").unwrap().unwrap();
    assert_eq!(first.kind, 0xabcd);
    assert_eq!(first.body, b"hi");
    assert_eq!(first.consumed, packet.len());
    assert_eq!(
        frame(&coalesced[first.consumed..], b"TQClient")
            .unwrap()
            .unwrap(),
        first
    );
    assert!(frame(packet, b"TQServer").is_err());
    for length in [0u16, 3, 1025, u16::MAX] {
        let mut bytes = packet.to_vec();
        bytes[..2].copy_from_slice(&length.to_le_bytes());
        assert!(frame(&bytes, b"TQClient").is_err());
    }
}
fn synthetic_greeting(explicit: bool) -> Vec<u8> {
    let mut bytes = vec![0; 15];
    let mut append = |value: &[u8]| {
        bytes.extend_from_slice(&(value.len() as u32).to_le_bytes());
        bytes.extend_from_slice(value);
    };
    append(if explicit {
        b"123456789012"
    } else {
        b"12345678901"
    });
    append(b"12345678");
    append(b"abcdefgh");
    if explicit {
        append(b"ABCD");
        append(b"05");
    }
    append(b"012345");
    bytes.extend_from_slice(b"TQServer");
    let length = (bytes.len() - 11) as u32;
    bytes[11..15].copy_from_slice(&length.to_le_bytes());
    bytes
}
#[test]
fn both_native_dh_modes_and_truncated_greetings() {
    // Synthetic table checks protocol shape; the real original table/KAT is
    // checked by verify-protocol, independently of these parser regressions.
    let initial = Blowfish { words: [0; 1042] };
    for explicit in [false, true] {
        let plain = synthetic_greeting(explicit);
        let mut wire = plain.clone();
        let mut cipher = Cfb {
            cipher: initial.clone().keyed(b"DR654dt34trg4UI6").unwrap(),
            iv: [0; 8],
            index: 0,
        };
        cipher.encrypt(&mut wire);
        let result = hello(&initial, &wire).unwrap();
        assert_eq!(result["explicitDhParameters"], explicit);
        assert_eq!(result["plaintextSha256"], sha(&plain));
        for end in 0..wire.len() {
            assert!(hello(&initial, &wire[..end]).is_err());
        }
    }
    assert!(initial.clone().keyed(&[0; 64]).is_ok());
    assert!(initial.clone().keyed(&[0; 73]).is_err());
}
#[test]
fn client_reply_uses_separate_seven_byte_prefix_and_cipher() {
    let initial = Blowfish { words: [0; 1042] };
    let mut plain = vec![0; 11];
    for value in [&b"1234567890"[..], &b"1234ABCD"[..]] {
        plain.extend_from_slice(&(value.len() as u32).to_le_bytes());
        plain.extend_from_slice(value);
    }
    plain.extend_from_slice(b"TQClient");
    let length = (plain.len() - 7) as u32;
    plain[7..11].copy_from_slice(&length.to_le_bytes());
    let mut wire = plain.clone();
    let mut cipher = Cfb {
        cipher: initial.clone().keyed(b"DR654dt34trg4UI6").unwrap(),
        iv: [0; 8],
        index: 0,
    };
    cipher.encrypt(&mut wire);
    assert_eq!(
        client_reply(&initial, &wire).unwrap()["plaintextSha256"],
        sha(&plain)
    );
    assert!(client_reply(&initial, &wire[..wire.len() - 1]).is_err());
}
