use super::*;
#[test]
fn minimal_dh_bytes_are_followed_by_zeros_not_left_padded() {
    let key = native_key(&[5], 64).unwrap();
    assert_eq!(key[0], 5);
    assert!(key[1..].iter().all(|b| *b == 0));
    assert!(native_key(&[], 64).is_err());
    assert!(native_key(&[0, 5], 64).is_err());
    assert!(native_key(&[5; 65], 64).is_err());
    assert!(native_key(&[5], 0).is_err());
    assert!(native_key(&[5], 73).is_err());
}
#[test]
fn vector_hex_is_ascii_even_and_bounded() {
    assert_eq!(unhex("aB00ff").unwrap(), [171, 0, 255]);
    for text in ["f", "gg", "💀", "0é"] {
        assert!(unhex(text).is_err());
    }
    assert!(unhex(&"00".repeat(16385)).is_err());
}
#[test]
fn rust_dh_matches_independent_public_full_and_short_secret_vectors() {
    let fixture: Fixture =
        serde_json::from_str(include_str!("../../../protocol/vectors.json")).unwrap();
    for vector in fixture.vectors {
        let minimal = derive_secret(&vector).unwrap();
        assert_eq!(
            native_key(&minimal, vector.dh_size).unwrap(),
            unhex(&vector.native_key_hex).unwrap()
        );
    }
}
#[test]
fn changed_dh_public_values_exponents_and_shared_secret_are_rejected() {
    for field in [
        "serverPublicHex",
        "clientPublicHex",
        "serverPrivateHex",
        "clientPrivateHex",
        "minimalSecretHex",
    ] {
        let mut fixture: Value =
            serde_json::from_str(include_str!("../../../protocol/vectors.json")).unwrap();
        fixture["vectors"][0][field] = json!("00");
        let fixture: Fixture = serde_json::from_value(fixture).unwrap();
        assert!(derive_secret(&fixture.vectors[0]).is_err());
    }
}
#[test]
fn published_fixture_has_only_public_synthetic_claims() {
    let fixture: Fixture =
        serde_json::from_str(include_str!("../../../protocol/vectors.json")).unwrap();
    assert!(fixture.synthetic_only);
    assert!(!fixture.full_session_verified);
    assert_eq!(fixture.vectors.len(), 4);
    assert_eq!(
        fixture
            .vectors
            .iter()
            .filter(|v| v.minimal_secret_hex.len() == 2)
            .count(),
        2
    );
}
