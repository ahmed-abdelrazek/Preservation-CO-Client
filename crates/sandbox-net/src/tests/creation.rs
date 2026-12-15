use super::*;

#[test]
fn broadcast_uses_native_packed_string_and_encoded_budget() {
    let packet = broadcast("hi").unwrap();
    assert_eq!(
        packet,
        [18, 0, 2, 8, 3, 0, 0, 0, 0, 0, 0, 0, 1, 2, b'h', b'i', 0, 0]
    );
    assert!(broadcast(&"中".repeat(40)).is_ok());
    assert!(broadcast(&"中".repeat(41)).is_err());
    assert!(broadcast("").is_err());
    assert!(broadcast("🙂").is_err());
    let mut talk = Talk {
        sender_lookface: 0,
        channel: 2000,
        color: 0xffffff,
        sender: "Player".into(),
        recipient: "ALLUSERS".into(),
        message: "中".repeat(127) + "!",
        trailer: vec![],
    };
    assert_eq!(
        Talk::decode(&talk.encode().unwrap()).unwrap().message,
        talk.message
    );
    talk.message.push('!');
    assert!(talk.encode().is_err());
}
#[test]
fn registration_uses_native_words_identity_and_bounded_plain_strings() {
    let mut c = Credentials {
        identity: 42,
        ready: true,
        ..Default::default()
    };
    c.account[..4].copy_from_slice(b"test");
    c.password[..4].copy_from_slice(b"pass");
    let bytes = c.request("NewArcher", 2002, 40).unwrap();
    assert_eq!(bytes.len(), 60);
    assert_eq!(&bytes[36..40], b"pass");
    assert_eq!(packet::word(&bytes, 52).unwrap(), 2002);
    assert_eq!(packet::word(&bytes, 54).unwrap(), 40);
    assert_eq!(packet::dword(&bytes, 56).unwrap(), 42);
    assert!(c.request("Again", 1003, 10).is_err());
    c.pending = false;
    assert!(c.request("abcdefghijklmnop", 1003, 10).is_err());
    assert!(c.request("Valid", 1005, 10).is_err());
    c.clear();
    assert!(c.password.iter().all(|b| *b == 0));
}
#[test]
fn system_talk_requires_exact_strings_and_complete_bounds() {
    let mut bytes = vec![0; 25];
    bytes[2..4].copy_from_slice(&1004_u16.to_le_bytes());
    bytes[8..10].copy_from_slice(&2101_u16.to_le_bytes());
    bytes[24] = 4;
    for s in ["SYSTEM", "ALLUSERS", "", "NEW_ROLE"] {
        bytes.push(s.len() as u8);
        bytes.extend_from_slice(s.as_bytes());
    }
    let length = bytes.len() as u16;
    bytes[..2].copy_from_slice(&length.to_le_bytes());
    let talk = Talk::decode(&bytes).unwrap();
    assert!(talk.system());
    assert_eq!(talk.message, "NEW_ROLE");
    let mut native = bytes.clone();
    native.extend_from_slice(&[0xa1, 0xb2, 0xc3]);
    let length = native.len() as u16;
    native[..2].copy_from_slice(&length.to_le_bytes());
    assert_eq!(
        Talk::decode(&native).unwrap().trailer,
        vec![0xa1, 0xb2, 0xc3]
    );
    bytes.push(0);
    let length = bytes.len() as u16;
    bytes[..2].copy_from_slice(&length.to_le_bytes());
    assert!(Talk::decode(&bytes).is_err());
}
