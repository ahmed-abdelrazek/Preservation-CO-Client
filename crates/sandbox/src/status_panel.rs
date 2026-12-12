//! Status-icon panel (native UserAttribMgr, Conquer.exe 0x4cded8..0x4cdb84).
//! Pure layout/text logic; drawing and hover live in `world_ui` / `renderer`.
use sandbox_data::status_tips::{Kind, StatusTips, Tip};
use sandbox_net::{state::StatusIcon, telemetry::Calendar};
use std::time::Instant;

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub id: u32,
    /// Viewport-space rectangle of this icon's slot.
    pub rect: [f32; 4],
    /// 3D effect drawn in the cell (wins over the 2D art, as the ini documents).
    pub effect: Option<String>,
}

/// Slots in native order (0x4ced67): higher PriorityLevel first; equal priorities
/// put the larger value first. Slot `n` is column `n % Col`, row `n / Col`
/// (0x4cda7b). Entries without a StatusTips definition are not drawn.
pub fn cells(tips: &StatusTips, icons: &[StatusIcon], origin: [f32; 2], now: Instant) -> Vec<Cell> {
    let place = tips.place;
    let mut shown: Vec<(&Tip, u64)> = icons
        .iter()
        .filter_map(|icon| Some((tips.tips.get(&icon.id)?, icon.remaining(now))))
        .collect();
    shown.sort_by(|(a, av), (b, bv)| {
        b.priority
            .cmp(&a.priority)
            .then(bv.cmp(av))
            .then(a.id.cmp(&b.id))
    });
    shown
        .into_iter()
        .take((place.rows * place.columns) as usize)
        .enumerate()
        .map(|(slot, (tip, _))| {
            let slot = slot as u32;
            Cell {
                id: tip.id,
                rect: [
                    origin[0] + (slot % place.columns * place.icon_width) as f32,
                    origin[1] + (slot / place.columns * place.icon_height) as f32,
                    place.icon_width as f32,
                    place.icon_height as f32,
                ],
                effect: tip.effect.clone(),
            }
        })
        .collect()
}

/// Replaces printf-style `%u` / `%02u` tokens with `values`, in order.
pub fn format_values(format: &str, values: &[u32]) -> String {
    let mut out = String::new();
    let mut values = values.iter();
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut width = String::new();
        while let Some(d) = chars.peek().copied().filter(char::is_ascii_digit) {
            width.push(d);
            chars.next();
        }
        if chars.peek() == Some(&'u') {
            chars.next();
            let value = values.next().copied().unwrap_or(0);
            let zero = width.starts_with('0');
            let width: usize = width.trim_start_matches('0').parse().unwrap_or(0);
            if zero {
                out.push_str(&format!("{value:0width$}"));
            } else {
                out.push_str(&format!("{value:width$}"));
            }
        } else {
            out.push('%');
            out.push_str(&width);
        }
    }
    out
}

/// Native mode 2 (0x4cdb84): hours are `(s / 3600) % 24`; a zero hour drops the
/// hour field, and a zero minute after it drops the minute field too.
pub fn remaining_text(format: &str, seconds: u64) -> String {
    let (h, m, s) = (
        ((seconds / 3600) % 24) as u32,
        ((seconds / 60) % 60) as u32,
        (seconds % 60) as u32,
    );
    let mut words: Vec<&str> = format.split(' ').collect();
    let mut values = vec![h, m, s];
    let drop_token = |words: &mut Vec<&str>, values: &mut Vec<u32>| {
        if let Some(index) = words.iter().position(|w| w.contains('%')) {
            words.remove(index);
            values.remove(0);
        }
    };
    if h == 0 {
        drop_token(&mut words, &mut values);
        if m == 0 {
            drop_token(&mut words, &mut values);
        }
    }
    format_values(&words.join(" "), &values)
}

/// Native mode 1: the expiry as a server calendar date (year/month/day/hour).
pub fn expiry_text(format: &str, date: Calendar) -> String {
    format_values(format, &[date.year as u32, date.month, date.day, date.hour])
}

/// Tooltip rows `(text, color)`: name, value line, note. A control without
/// any text has no tooltip.
pub fn lines(
    tip: &Tip,
    icon: &StatusIcon,
    now: Instant,
    expiry: Option<Calendar>,
) -> Vec<(String, [u8; 3])> {
    let mut rows = Vec::new();
    if !tip.name.is_empty() {
        rows.push((tip.name.clone(), [255, 255, 0]));
    }
    let value = if tip.format.is_empty() {
        None
    } else {
        match tip.kind {
            Kind::Remaining => Some(remaining_text(&tip.format, icon.remaining(now))),
            Kind::Expiry => expiry.map(|date| expiry_text(&tip.format, date)),
            Kind::Count | Kind::Clickable => None,
        }
    };
    if let Some(value) = value.filter(|v| !v.trim().is_empty()) {
        rows.push((value, [255, 255, 255]));
    }
    if !tip.note.is_empty() {
        rows.push((tip.note.clone(), [200, 200, 200]));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tips() -> StatusTips {
        StatusTips::parse(
            b"[Place]\n[19]\nType=1\nName=Double~EXP\nNum=Remaining~time:~%02uHr~%02uMin~%02uSec\nPriorityLevel=1\nNote=Double\nEffect=DblExpFlag\n[18]\nType=2\nName=Blessing\nNum=Expired~date:~%04u/%02u/%02u/%02u\nPriorityLevel=2\nNote=n\nEffect=BlessFlag\n[21]\nType=1\nName=Curse\nNum=Remaining~time:~%02uHr~%02uMin~%02uSec\nPriorityLevel=1\nNote=c\nEffect=CurseFlag\n",
        )
    }
    fn icon(id: u32, mode: u8, seconds: u64, at: Instant) -> StatusIcon {
        StatusIcon {
            id,
            mode,
            seconds,
            received: at,
        }
    }
    #[test]
    fn slots_follow_priority_then_larger_value_and_use_the_native_grid() {
        let now = Instant::now();
        let icons = [
            icon(19, 2, 100, now),
            icon(21, 2, 900, now),
            icon(18, 1, 5, now),
            icon(99, 2, 1, now),
        ];
        let cells = cells(&tips(), &icons, [30., 95.], now);
        let ids: Vec<_> = cells.iter().map(|c| c.id).collect();
        assert_eq!(ids, [18, 21, 19], "undefined ids are skipped");
        assert_eq!(cells[0].rect, [30., 95., 30., 30.]);
        assert_eq!(cells[2].rect, [90., 95., 30., 30.]);
        assert_eq!(cells[0].effect.as_deref(), Some("BlessFlag"));
    }
    #[test]
    fn a_sixth_icon_wraps_to_the_second_row() {
        let mut t = tips();
        t.place.columns = 2;
        let now = Instant::now();
        let icons = [
            icon(19, 2, 1, now),
            icon(21, 2, 2, now),
            icon(18, 1, 3, now),
        ];
        let cells = cells(&t, &icons, [0., 0.], now);
        assert_eq!(cells[2].rect, [0., 30., 30., 30.]);
    }
    #[test]
    fn printf_tokens_and_native_time_fields() {
        assert_eq!(
            format_values("%04u/%02u|%u|%3u", &[7, 3, 9, 5]),
            "0007/03|9|  5"
        );
        assert_eq!(format_values("100%", &[]), "100%");
        let f = "Remaining time: %02uHr %02uMin %02uSec";
        assert_eq!(
            remaining_text(f, 3 * 3600 + 5 * 60 + 9),
            "Remaining time: 03Hr 05Min 09Sec"
        );
        assert_eq!(remaining_text(f, 5 * 60 + 9), "Remaining time: 05Min 09Sec");
        assert_eq!(remaining_text(f, 9), "Remaining time: 09Sec");
        // Native keeps only (seconds / 3600) % 24 hours.
        assert_eq!(
            remaining_text(f, 25 * 3600 + 1),
            "Remaining time: 01Hr 00Min 01Sec"
        );
    }
    #[test]
    fn tooltips_show_name_value_and_note_and_never_use_the_host_date() {
        let now = Instant::now();
        let t = tips();
        let remaining = lines(&t.tips[&19], &icon(19, 2, 61, now), now, None);
        assert_eq!(remaining[1].0, "Remaining time: 01Min 01Sec");
        // The expiry line needs the server calendar; without it only name and note remain.
        let none = lines(&t.tips[&18], &icon(18, 1, 5, now), now, None);
        assert_eq!(none.len(), 2);
        let date = Calendar {
            year: 2026,
            month: 12,
            day: 25,
            hour: 7,
            minute: 0,
            second: 0,
            weekday: 5,
        };
        let some = lines(&t.tips[&18], &icon(18, 1, 5, now), now, Some(date));
        assert_eq!(some[1].0, "Expired date: 2026/12/25/07");
    }
}
