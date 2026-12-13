use super::*;
#[test]
fn swf_sizes_and_truncated_tags_are_bounded() {
    for bytes in [
        &b""[..],
        &b"CWS\x06\xff\xff\xff\xff"[..],
        &b"FWS\x06\x09\0\0\0\0"[..],
    ] {
        assert!(extract(bytes, None).is_err());
    }
    assert_eq!(rgba(64, 32, 0, 128), Rgba([128, 64, 0, 128]));
    assert_eq!(rgba(255, 255, 255, 0), Rgba([0, 0, 0, 0]));
}
