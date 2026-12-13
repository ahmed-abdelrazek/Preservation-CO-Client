use super::*;

#[test]
fn bounded_reader_reports_the_exact_failed_offset() {
    let mut reader = SliceReader::new("fixture", &[0x34, 0x12, 0xAA]);
    assert_eq!(reader.read_u16_le().unwrap(), 0x1234);

    let error = reader.read_u32_le().unwrap_err();
    assert_eq!(
        error,
        ContentError::Truncated {
            context: "fixture",
            offset: 2,
            needed: 4,
            available: 1,
        }
    );
}
