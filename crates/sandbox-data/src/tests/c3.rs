use super::*;

#[test]
fn rejects_non_c3_payloads() {
    let error = C3Document::parse(&[0; 16]).unwrap_err();
    assert!(error.to_string().contains("MAXFILE C3"));
}

#[test]
fn accepts_an_empty_c3_container() {
    let mut bytes = [0_u8; 16];
    bytes[..11].copy_from_slice(b"MAXFILE C3 ");
    let document = C3Document::parse(&bytes).unwrap();
    assert!(document.meshes.is_empty());
    assert!(document.motions.is_empty());
}
