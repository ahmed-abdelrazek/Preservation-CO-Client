use super::*;
#[test]
fn protocol_lines_are_bounded_and_require_termination() {
    assert_eq!(line(&mut &b"hello\n"[..]).unwrap(), "hello");
    assert!(line(&mut &b"unterminated"[..]).is_err());
    let mut huge = vec![b'a'; 256];
    huge.push(b'\n');
    assert!(line(&mut huge.as_slice()).is_err());
}
