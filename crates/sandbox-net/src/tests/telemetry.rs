use super::*;
fn time(year: u32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Vec<u8> {
    let mut b = vec![0; 36];
    b[0] = 36;
    b[2..4].copy_from_slice(&1033_u16.to_le_bytes());
    for (offset, value) in [
        (8, year),
        (12, month),
        (16, 999),
        (20, day),
        (24, hour),
        (28, minute),
        (32, second),
    ] {
        b[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    b
}
#[test]
fn server_calendar_advances_across_leap_day_and_year_without_host_time() {
    let now = Instant::now();
    let mut t = Telemetry::default();
    assert!(t.snapshot().calendar(now).is_none());
    t.time(&time(100, 1, 28, 23, 59, 59), now).unwrap();
    assert_eq!(
        t.snapshot()
            .calendar(now + Duration::from_secs(1))
            .unwrap()
            .label(),
        "02/29/2000 Tuesday 00:00"
    );
    t.time(&time(99, 11, 31, 23, 59, 59), now).unwrap();
    assert_eq!(
        t.snapshot()
            .calendar(now + Duration::from_secs(61))
            .unwrap()
            .label(),
        "01/01/2000 Saturday 00:01"
    );
    t.time(&time(70, 0, 0, 16, 42, 0), now).unwrap();
    assert_eq!(
        t.snapshot().calendar(now).unwrap().label(),
        "12/31/1969 Wednesday 16:42"
    );
}
#[test]
fn blessing_expiry_stays_at_the_receipt_deadline_across_clock_updates() {
    let start = Instant::now();
    let received = start + Duration::from_millis(750);
    let mut t = Telemetry::default();
    assert!(t.snapshot().calendar_after(received, 2).is_none());
    t.time(&time(126, 11, 31, 23, 59, 57), start).unwrap();
    let expiry = t.snapshot().calendar_after(received, 2).unwrap();
    assert_eq!(expiry.label(), "12/31/2026 Thursday 23:59");
    assert_eq!(expiry.second, 59);
    for seconds in [1, 3, 3603] {
        let now = start + Duration::from_secs(seconds);
        let sample = if seconds == 1 {
            time(126, 11, 31, 23, 59, 58)
        } else {
            time(127, 0, 1, (seconds / 3600) as u32, 0, 0)
        };
        t.time(&sample, now).unwrap();
        assert_eq!(t.snapshot().calendar_after(received, 2), Some(expiry));
    }
}
#[test]
fn time_validation_retains_raw_and_unknown_subtypes_do_not_change_anchor() {
    let now = Instant::now();
    let mut t = Telemetry::default();
    let mut b = time(126, 11, 5, 2, 30, 0);
    t.time(&b, now).unwrap();
    let old = t.snapshot().calendar(now);
    b[4] = 1;
    t.time(&b, now).unwrap();
    assert_eq!(t.snapshot().calendar(now), old);
    assert_eq!(t.snapshot().time_raw.unwrap()[4], 1);
    b[4] = 0;
    b[12..16].copy_from_slice(&12_u32.to_le_bytes());
    t.time(&b, now).unwrap();
    assert!(t.snapshot().calendar(now).is_none());
    assert!(t.time(&b[..35], now).is_err());
    t.reset();
    assert!(t.snapshot().time_raw.is_none());
}
#[test]
fn ping_matches_native_timestamp_and_never_bursts_or_accepts_stale_echoes() {
    let now = Instant::now();
    let mut t = Telemetry::default();
    let request = items::Action::decode(&t.poll_ping(now, u32::MAX).unwrap()).unwrap();
    assert_eq!(
        (request.kind, request.identity, request.parameter),
        (27, 0, 0)
    );
    assert!(t.poll_ping(now + Duration::from_secs(1), 0).is_none());
    t.ping(
        items::Action {
            timestamp: 0,
            ..request
        },
        now + Duration::from_millis(10),
    );
    assert_eq!(t.snapshot().ping_ms, None);
    t.ping(request, now + Duration::from_millis(47));
    assert_eq!(t.snapshot().ping_ms, Some(47));
    assert!(t.poll_ping(now + Duration::from_secs(4), 0).is_none());
    let next =
        items::Action::decode(&t.poll_ping(now + Duration::from_secs(5), 0).unwrap()).unwrap();
    t.ping(request, now + Duration::from_secs(6));
    assert_eq!(t.snapshot().ping_ms, Some(47));
    t.ping(next, now + Duration::from_secs(14));
    assert_eq!(t.snapshot().ping_ms, Some(47));
    assert!(t.poll_ping(now + Duration::from_secs(100), 123).is_some());
    assert!(t.poll_ping(now + Duration::from_secs(100), 124).is_none());
}

#[test]
fn tick_reply_encodes_native_xor_timestamp_and_short_or_normal_name_checksum() {
    let mut req = vec![0_u8; 32];
    req[0..2].copy_from_slice(&32_u16.to_le_bytes());
    req[2..4].copy_from_slice(&1012_u16.to_le_bytes());
    req[4..8].copy_from_slice(&4_983_956_u32.to_le_bytes());
    let junk = [1_u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

    let short = super::tick_reply(&req, 4_983_956, b"abc", 0, junk).unwrap();
    assert_eq!(short.len(), 32);
    assert_eq!(packet::word(&short, 2).unwrap(), 1012);
    assert_eq!(packet::dword(&short, 4).unwrap(), 4_983_956);
    assert_eq!(packet::dword(&short, 8).unwrap(), 4_983_956 ^ 1);
    assert_eq!(&short[12..28], &junk);
    assert_eq!(packet::dword(&short, 28).unwrap(), 0x9d4b_5703);

    let normal = super::tick_reply(&req, 4_983_956, b"test1", 12_345, junk).unwrap();
    assert_eq!(packet::dword(&normal, 8).unwrap(), 4_983_956 ^ 12_345);
    assert_eq!(
        packet::dword(&normal, 28).unwrap(),
        u32::from(b't' ^ 0x23) | (u32::from(b'e' ^ 0x98) << 8)
    );

    assert!(super::tick_reply(&req[..31], 4_983_956, b"test1", 1, junk).is_err());
    let mut big = vec![0_u8; 33];
    big[0..2].copy_from_slice(&33_u16.to_le_bytes());
    big[2..4].copy_from_slice(&1012_u16.to_le_bytes());
    assert!(super::tick_reply(&big, 4_983_956, b"test1", 1, junk).is_err());
}
