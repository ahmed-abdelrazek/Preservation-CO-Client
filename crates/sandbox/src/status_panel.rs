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
    /// 2D ANI icon key (e.g. `KnightIcon_*` from `effect.ani`) when no 3D effect applies.
    pub icon: Option<String>,
}

/// Slots in native order (0x4ced67): higher PriorityLevel first; equal priorities
/// put the larger value first. Slot `n` is column `n % Col`, row `n / Col`
/// (0x4cda7b). Entries without a StatusTips definition are not drawn.
pub fn cells(tips: &StatusTips, icons: &[StatusIcon], origin: [f32; 2], now: Instant) -> Vec<Cell> {
    let place = tips.place;
    let stride_x = place.icon_width + place.bare;
    let stride_y = place.icon_height + place.bare;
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
    // The clickable rank belongs next to Heaven Blessing, ahead of training.
    if let Some(index) = shown
        .iter()
        .position(|(tip, _)| (36..=43).contains(&tip.id))
    {
        let rank = shown.remove(index);
        let slot = shown.iter().position(|(tip, _)| tip.id == 18).map_or_else(
            || {
                shown
                    .iter()
                    .position(|(tip, _)| tip.priority <= 1)
                    .unwrap_or(shown.len())
            },
            |i| i + 1,
        );
        shown.insert(slot, rank);
    }
    if let Some(index) = shown.iter().position(|(tip, _)| tip.id == 44)
        && let Some(training) = shown.iter().position(|(tip, _)| tip.id == 32)
        && training < index
    {
        let share = shown.remove(index);
        shown.insert(training, share);
    }
    shown
        .into_iter()
        .take((place.rows * place.columns) as usize)
        .enumerate()
        .map(|(slot, (tip, _))| {
            let slot = slot as u32;
            Cell {
                id: tip.id,
                rect: [
                    origin[0] + (slot % place.columns * stride_x) as f32,
                    origin[1] + (slot / place.columns * stride_y) as f32,
                    place.icon_width as f32,
                    place.icon_height as f32,
                ],
                effect: tip.effect.clone(),
                icon: tip.icon.clone(),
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
        if matches!(chars.peek(), Some('u' | 'd')) {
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

pub struct Extra<'a> {
    pub expiry: Option<Calendar>,
    pub mentor_power: Option<(u32, u32)>,
    pub training_points: u32,
    pub nobility: Option<&'a sandbox_net::battle_power::Nobility>,
}
fn format_commas(value: u64) -> String {
    let s = value.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
/// Tooltip rows `(text, color)`: native white text matching StatusTips.ini and
/// Conqueror's dynamic Online Training / Nobility status tooltips.
pub fn lines(
    tip: &Tip,
    icon: &StatusIcon,
    now: Instant,
    extra: Extra<'_>,
) -> Vec<(String, [u8; 3])> {
    const WHITE: [u8; 3] = [255, 255, 255];
    if tip.id == 32 {
        return vec![
            (
                if tip.name.is_empty() {
                    "Online Training".into()
                } else {
                    tip.name.clone()
                },
                WHITE,
            ),
            (
                "The effect of the online training is the same as that of the offline training. You will obtain 10 training points each minute."
                    .into(),
                WHITE,
            ),
            (
                format!("Now you've got {} training points.", extra.training_points),
                WHITE,
            ),
        ];
    }
    if (36..=43).contains(&tip.id) {
        let rank_name = match tip.id {
            37 => "Knight",
            38 => "Baron",
            39 => "Earl",
            40 => "Duke",
            41 => "Prince",
            42 => "King",
            43 => "Queen",
            _ => "Commoner",
        };
        let donation = extra.nobility.map_or(0, |n| n.donation);
        let ranking = extra
            .nobility
            .filter(|n| n.ranking >= 0)
            .map_or_else(|| "--".into(), |n| (n.ranking + 1).to_string());
        return vec![
            (format!("Donation: {}", format_commas(donation)), WHITE),
            (format!("Ranking: {ranking}"), WHITE),
            (format!("Noble Rank: {rank_name}"), WHITE),
            (
                "Players above level 70 can donate silver to win a noble rank and battle power bonus."
                    .into(),
                WHITE,
            ),
        ];
    }
    let mut rows = Vec::new();
    if !tip.name.is_empty() {
        rows.push((tip.name.clone(), WHITE));
    }
    let value = if tip.id == 44 {
        extra
            .mentor_power
            .map(|(master, shared)| format_values(&tip.format, &[master, shared]))
    } else if tip.format.is_empty() {
        None
    } else {
        match tip.kind {
            Kind::Remaining => Some(remaining_text(&tip.format, icon.remaining(now))),
            Kind::Expiry => extra.expiry.map(|date| expiry_text(&tip.format, date)),
            Kind::Count | Kind::Clickable => None,
        }
    };
    if let Some(value) = value.filter(|v| !v.trim().is_empty()) {
        rows.push((value, WHITE));
    }
    if !tip.note.is_empty() {
        rows.push((tip.note.clone(), WHITE));
    }
    rows
}

#[cfg(test)]
#[path = "tests/status_panel.rs"]
mod tests;
