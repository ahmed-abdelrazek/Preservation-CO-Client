use super::*;

const SAMPLE: &[u8] = b"[11000401]\nWoundDelay=50\nBlockDelay=60\nDieDelay=300\n\n\
[22420402]\nWoundDelay=51\nBlockDelay=61\nDieDelay=310\n\n\
[32500403]\nWoundDelay=52\nBlockDelay=62\nDieDelay=320\n\n\
[11611401]\nWoundDelay=53\nBlockDelay=63\nDieDelay=330\n";

#[test]
fn native_keys_are_built_from_body_distance_relative_weapon_and_action() {
    assert_eq!(Table::key(1, 1, 0, 0, 401), 11_000_401);
    assert_eq!(Table::key(1002, 2, 0, 420, 402), 22_420_402);
    // The digits wrap modulo ten like the native expression.
    assert_eq!(Table::key(2012, 12, 0, 500, 403), 22_500_403);
    // The relative direction occupies the hundreds digit of the selector.
    assert_eq!(Table::key(1, 1, 3, 0, 401), 311_000_401);
}

#[test]
fn records_parse_by_key_and_missing_ones_stay_absent() {
    let table = Table::parse(SAMPLE).unwrap();
    assert_eq!(table.len(), 4);
    let delays = table.single(1, 1, 0, 401).unwrap();
    assert_eq!((delays.wound, delays.block, delays.die), (50, 60, 300));
    assert_eq!(table.single(2, 2, 420, 402).unwrap().die, 310);
    assert_eq!(table.single(2, 3, 500, 403).unwrap().die, 320);
    // A different distance, weapon class or action has no record.
    assert!(table.single(1, 3, 0, 401).is_none());
    assert!(table.single(1, 1, 420, 401).is_none());
    assert!(table.single(1, 1, 0, 404).is_none());
    assert!(table.single(5, 1, 0, 401).is_none());
    // Two-weapon records answer `dual` for their selector and action only.
    assert_eq!(table.dual(1, 1, 401).unwrap().die, 330);
    assert!(table.dual(1, 1, 402).is_none());
    assert!(table.dual(2, 2, 402).is_none());
}

#[test]
fn malformed_or_oversized_tables_are_rejected() {
    assert!(Table::parse(b"[11000401]\nWoundDelay=50\nBlockDelay=60\n").is_err());
    assert!(Table::parse(b"[11000401]\nWoundDelay=x\nBlockDelay=60\nDieDelay=1\n").is_err());
    assert!(Table::parse(b"[11000401]\nWoundDelay=70000\nBlockDelay=60\nDieDelay=1\n").is_err());
    assert!(Table::parse(&vec![b'a'; 3 * 1024 * 1024]).is_err());
    // Non-numeric sections are ignored; an empty file is an empty table.
    assert!(Table::parse(b"[Header]\nAmount=0\n").unwrap().is_empty());
}
