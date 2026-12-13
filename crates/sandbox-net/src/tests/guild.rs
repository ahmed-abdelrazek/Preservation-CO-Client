use super::*;
#[test]
fn guild_status_preserves_unknown_tail_and_bounds_native_leader_name() {
    let mut b = vec![0; 40];
    b[0] = 40;
    b[2..4].copy_from_slice(&1106_u16.to_le_bytes());
    b[4] = 42;
    b[20] = 100;
    b[21..27].copy_from_slice(b"Leader");
    b[39] = 0xab;
    let guild = Guild::decode(&b).unwrap();
    assert_eq!(guild.leader, "Leader");
    assert_eq!(guild.position(), "Guild Leader");
    assert_eq!(guild.raw[39], 0xab);
    for end in 0..37 {
        assert!(Guild::decode(&b[..end]).is_err());
    }
    b[21..37].fill(b'x');
    assert!(Guild::decode(&b).is_err());
}
