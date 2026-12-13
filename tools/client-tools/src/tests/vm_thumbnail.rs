use super::*;
#[test]
fn rgb565_colors_and_optional_native_size_header_are_exact() {
    let raw = [0x00, 0xf8, 0xe0, 0x07, 0x1f, 0x00];
    assert_eq!(
        decode(&raw, 3, 1).unwrap(),
        [255, 0, 0, 0, 255, 0, 0, 0, 255]
    );
    let header = [0x80, 0x07, 0x38, 0x04]; // Native display is 1920x1080, independent of thumbnail size.
    let with_header = [header.as_slice(), raw.as_slice()].concat();
    assert_eq!(
        decode(&with_header, 3, 1).unwrap(),
        decode(&raw, 3, 1).unwrap()
    );
    assert!(decode(&raw[..5], 3, 1).is_err());
    assert!(decode(&raw, 0, 1).is_err());
    assert!(decode(&raw, 4097, 1).is_err());
}
