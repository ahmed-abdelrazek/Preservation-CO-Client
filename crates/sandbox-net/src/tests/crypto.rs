use super::*;
#[test]
fn rc5_known_answer_and_account_counter_wrap() {
    assert_eq!(
        &rc5_encrypt([0; 16], [0; 16])[..8],
        &[0x21, 0xa5, 0xdb, 0xee, 0x15, 0x4b, 0x8f, 0x6d]
    );
    let plain: Vec<u8> = (0..70000).map(|i| i as u8).collect();
    for ipc in [false, true] {
        let mut cipher = AccountCipher::new(ipc);
        let mut wire = plain.clone();
        for part in wire.chunks_mut(7) {
            cipher.inverse(part);
        }
        AccountCipher::new(ipc).apply(&mut wire);
        assert_eq!(wire, plain);
    }
    let mut known = [0; 3];
    AccountCipher::new(false).apply(&mut known);
    assert_eq!(known, [0x45, 0x48, 0x5b]);
}
#[test]
fn native_key_bound_does_not_truncate_to_56_bytes() {
    let initial = Blowfish { words: [0; 1042] };
    let key: [u8; 64] = std::array::from_fn(|i| i as u8 + 1);
    assert!(initial.clone().keyed(&key).is_ok());
    assert!(initial.clone().keyed(&[1; 73]).is_err());
    assert_ne!(
        initial.clone().keyed(&key).unwrap().block([0; 8]),
        initial.keyed(&key[..56]).unwrap().block([0; 8])
    );
}
#[test]
fn volatile_wipe_helpers_clear_buffers_and_ciphers_drop_cleanly() {
    let mut bytes = [0xA5_u8; 32];
    wipe_bytes(&mut bytes);
    assert!(bytes.iter().all(|&b| b == 0));

    let mut words = [0xDEAD_BEEF_u32; 16];
    wipe_words(&mut words);
    assert!(words.iter().all(|&w| w == 0));

    let cfb = Cfb {
        cipher: Blowfish { words: [1; 1042] },
        iv: [2; 8],
        index: 3,
    };
    drop(cfb);
    drop(AccountCipher::new(false));
}
