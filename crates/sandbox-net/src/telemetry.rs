//! Native 1033 server wall clock and 1009/27 round-trip timing.
use crate::{Result, items, packet};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Calendar {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// Sunday = 0, as in the original CRT tm structure.
    pub weekday: usize,
}
impl Calendar {
    pub fn label(self) -> String {
        let day = [
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
        ][self.weekday];
        format!(
            "{:02}/{:02}/{} {day} {:02}:{:02}",
            self.month, self.day, self.year, self.hour, self.minute
        )
    }
}

#[derive(Clone, Copy)]
struct Clock {
    seconds: i64,
    received: Instant,
}
#[derive(Clone, Copy, Default)]
pub struct Snapshot {
    pub ping_ms: Option<u32>,
    clock: Option<Clock>,
    /// Preserve subtype, ignored year-day and unknown native bytes.
    pub time_raw: Option<[u8; 36]>,
}
impl Snapshot {
    pub fn calendar(self, now: Instant) -> Option<Calendar> {
        self.calendar_after(now, 0)
    }
    /// Map a fixed deadline to the server calendar, including when the
    /// latest 1033 sample arrived after the status or its expiry.
    pub fn calendar_after(self, received: Instant, extra: u64) -> Option<Calendar> {
        let clock = self.clock?;
        let deadline = received.checked_add(Duration::from_secs(extra))?;
        let seconds = if deadline >= clock.received {
            let ahead = deadline.duration_since(clock.received);
            clock
                .seconds
                .checked_add(ahead.as_secs().try_into().ok()?)?
        } else {
            // A fraction of a second before midnight still belongs to yesterday.
            let behind = clock.received.duration_since(deadline);
            let whole = i64::try_from(behind.as_secs()).ok()?;
            clock
                .seconds
                .checked_sub(whole)?
                .checked_sub(i64::from(behind.subsec_nanos() != 0))?
        };
        calendar(seconds)
    }
}

#[derive(Default)]
pub struct Telemetry {
    snapshot: Snapshot,
    pending: Option<(u32, Instant)>,
    last_sent: Option<Instant>,
}
impl Telemetry {
    pub fn snapshot(&self) -> Snapshot {
        self.snapshot
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn time(&mut self, bytes: &[u8], now: Instant) -> Result<()> {
        packet::sized(bytes, 1033, 36)?;
        if bytes.len() != 36 {
            return Err("Unexpected native server-time size".into());
        }
        self.snapshot.time_raw = Some(bytes.try_into()?);
        // Native 0x4e7569 only handles subtype byte zero. Its tm_yday at 16
        // is overwritten by mktime; it is not a weekday or a timestamp.
        if bytes[4] != 0 {
            return Ok(());
        }
        let year = i64::from(packet::dword(bytes, 8)?);
        let month = packet::dword(bytes, 12)?;
        let day = packet::dword(bytes, 20)?;
        let hour = packet::dword(bytes, 24)?;
        let minute = packet::dword(bytes, 28)?;
        let second = packet::dword(bytes, 32)?;
        if year > 8099 || month > 11 || day > 31 || hour > 23 || minute > 59 || second > 60 {
            // Unknown/invalid display data must not become the host's clock or
            // abort an otherwise usable game session.
            self.snapshot.clock = None;
            return Ok(());
        }
        // Like mktime, normalize day zero and month-end overflow. Work in the
        // server's calendar domain, without host timezone/DST conversions.
        let days = days_from_civil(year + 1900, i64::from(month) + 1, 1) + i64::from(day) - 1;
        self.snapshot.clock = Some(Clock {
            seconds: days * 86400
                + i64::from(hour) * 3600
                + i64::from(minute) * 60
                + i64::from(second),
            received: now,
        });
        Ok(())
    }
    /// Worker-only, bounded to one outstanding probe; never paced by redraws.
    pub fn poll_ping(&mut self, now: Instant, timestamp: u32) -> Option<Vec<u8>> {
        if self
            .pending
            .is_some_and(|(_, sent)| now.saturating_duration_since(sent) < Duration::from_secs(8))
        {
            return None;
        }
        if self
            .last_sent
            .is_some_and(|sent| now.saturating_duration_since(sent) < Duration::from_secs(5))
        {
            return None;
        }
        self.pending = Some((timestamp, now));
        self.last_sent = Some(now);
        Some(
            items::Action {
                identity: 0,
                parameter: 0,
                kind: 27,
                timestamp,
            }
            .encode(),
        )
    }
    pub fn ping(&mut self, reply: items::Action, now: Instant) {
        if reply.kind != 27 {
            return;
        }
        if let Some((timestamp, sent)) = self.pending
            && reply.timestamp == timestamp
            && now.saturating_duration_since(sent) <= Duration::from_secs(8)
        {
            self.snapshot.ping_ms = Some(now.saturating_duration_since(sent).as_millis() as u32);
            self.pending = None;
        }
    }
}

/// Builds a native `MsgTick` (`1012`) heartbeat reply (`Conquer.exe 0x4ea274`,
/// `MsgServer.exe 0x41eb1c`).
pub fn tick_reply(
    received: &[u8],
    identity: u32,
    name_gbk: &[u8],
    client_ms: u32,
    junk: [u8; 16],
) -> Result<Vec<u8>> {
    packet::sized(received, 1012, 32)?;
    if received.len() != 32 {
        return Err("Unexpected native tick size".into());
    }
    if identity == 0 {
        return Err("Invalid tick identity".into());
    }
    let tick = client_ms.max(1);
    let check_data = if name_gbk.len() < 4 {
        0x9d4b_5703_u32
    } else {
        u32::from(name_gbk[0] ^ 0x23) | (u32::from(name_gbk[1] ^ 0x98) << 8)
    };
    let mut out = vec![0_u8; 32];
    out[0..2].copy_from_slice(&32_u16.to_le_bytes());
    out[2..4].copy_from_slice(&1012_u16.to_le_bytes());
    out[4..8].copy_from_slice(&identity.to_le_bytes());
    out[8..12].copy_from_slice(&(identity ^ tick).to_le_bytes());
    out[12..28].copy_from_slice(&junk);
    out[28..32].copy_from_slice(&check_data.to_le_bytes());
    Ok(out)
}

// Proleptic Gregorian conversion, independent of platform clocks/timezones.
fn days_from_civil(mut year: i64, month: i64, day: i64) -> i64 {
    year -= i64::from(month <= 2);
    let era = year.div_euclid(400);
    let y = year - era * 400;
    let m = month + if month > 2 { -3 } else { 9 };
    era * 146097 + y * 365 + y / 4 - y / 100 + (153 * m + 2) / 5 + day - 1 - 719468
}
/// Server-side native clock writer. The caller supplies its own UTC sample;
/// the client never uses this to invent a missing server clock.
pub fn encode_unix(seconds: i64) -> Result<Vec<u8>> {
    let date = calendar(seconds)
        .filter(|d| d.year >= 1900)
        .ok_or("Server clock outside native calendar range")?;
    let yday = days_from_civil(
        i64::from(date.year),
        i64::from(date.month),
        i64::from(date.day),
    ) - days_from_civil(i64::from(date.year), 1, 1);
    let mut bytes = vec![0; 36];
    bytes[0] = 36;
    bytes[2..4].copy_from_slice(&1033_u16.to_le_bytes());
    for (offset, value) in [
        (8, (date.year - 1900) as u32),
        (12, date.month - 1),
        (16, yday as u32),
        (20, date.day),
        (24, date.hour),
        (28, date.minute),
        (32, date.second),
    ] {
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    Ok(bytes)
}
fn calendar(seconds: i64) -> Option<Calendar> {
    let days = seconds.div_euclid(86400);
    let z = days.checked_add(719468)?;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    if !(1899..=9999).contains(&year) {
        return None;
    }
    let time = seconds.rem_euclid(86400);
    Some(Calendar {
        year: year as i32,
        month: month as u32,
        day: day as u32,
        hour: (time / 3600) as u32,
        minute: (time / 60 % 60) as u32,
        second: (time % 60) as u32,
        weekday: (days + 4).rem_euclid(7) as usize,
    })
}

#[cfg(test)]
#[path = "tests/telemetry.rs"]
mod tests;
