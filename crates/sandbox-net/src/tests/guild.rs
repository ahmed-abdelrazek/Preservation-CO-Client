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

#[test]
fn guild_1106_requests_1107_query_and_caches_1015_syndicate_name() {
    let mut state = crate::state::State::default();
    let mut b = vec![0; 40];
    b[0] = 40;
    b[2..4].copy_from_slice(&1106_u16.to_le_bytes());
    b[4..8].copy_from_slice(&42_u32.to_le_bytes());
    b[20] = 50;
    b[21..27].copy_from_slice(b"Leader");
    let first = Guild::decode(&b).unwrap();
    assert_eq!(state.guild(first), Some(42));
    // Neither an intervening spawn nor another 1106 should repeat the query.
    assert!(!state.request_guild_name(42));
    assert_eq!(state.guild(Guild::decode(&b).unwrap()), None);
    let mut peer_first = crate::state::State::default();
    assert!(peer_first.request_guild_name(42));
    assert_eq!(peer_first.guild(Guild::decode(&b).unwrap()), None);
    let mut full = crate::state::State::default();
    for id in 100..356 {
        assert!(full.request_guild_name(id));
    }
    assert!(!full.request_guild_name(42));
    assert_eq!(full.guild(Guild::decode(&b).unwrap()), Some(42));
    assert_eq!(full.guild(Guild::decode(&b).unwrap()), None);

    let mut pkt_1015 = vec![0_u8; 10];
    pkt_1015[2..4].copy_from_slice(&1015_u16.to_le_bytes());
    pkt_1015[4..8].copy_from_slice(&42_u32.to_le_bytes());
    pkt_1015[8] = 3; // NAMEACT_SYNDICATE
    pkt_1015[9] = 1;
    let name = b"Dragons";
    pkt_1015.push(name.len() as u8);
    pkt_1015.extend_from_slice(name);
    pkt_1015.extend_from_slice(&[0, 0]);
    let len = pkt_1015.len() as u16;
    pkt_1015[..2].copy_from_slice(&len.to_le_bytes());

    let decoded = crate::combat::RoleEffect::decode(&pkt_1015).unwrap();
    assert_eq!(decoded.actor, 42);
    assert_eq!(decoded.command, 3);
    assert_eq!(decoded.names, vec!["Dragons"]);
    state.guild_name(decoded.actor, decoded.names[0].clone());

    // Subsequent 1106 preserves the cached name and does not re-query.
    let second = Guild::decode(&b).unwrap();
    assert_eq!(state.guild(second), None);

    // Leaving guild (id = 0) clears it.
    b[4..8].copy_from_slice(&0_u32.to_le_bytes());
    assert_eq!(state.guild(Guild::decode(&b).unwrap()), None);
}
