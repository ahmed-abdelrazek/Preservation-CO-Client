//! Native XP-ready bar: Conquer 0x4a8a52 / 0x4db40c, twenty seconds.
use std::time::Duration;

pub const WINDOW: Duration = Duration::from_secs(20);

/// 3DEffect.ini name of the active-XP indicator (native 0x4db4ec).
pub const FIRE_EFFECT: &str = "KOfire01";

/// Art frame and the top-left corner of every extra-time block to draw.
pub type XpBlocks = (usize, Vec<[f32; 2]>);

pub fn bar(elapsed: Duration, viewport: [u32; 2]) -> Option<([f32; 4], usize)> {
    // Owner-requested lift above the taller, full-width rewrite HUD.
    const BOTTOM: u32 = 95;
    if elapsed >= WINDOW || viewport[0] <= 110 || viewport[1] < BOTTOM {
        return None;
    }
    let remaining = (20_000 - elapsed.as_millis() as u32).max(50);
    let left = 100 + (viewport[0] - 110) * (20_000 - remaining) / 20_000;
    let index = ((20_000 - remaining) * 510 / 20_000) as usize;
    Some((
        [
            left as f32,
            (viewport[1] - BOTTOM) as f32,
            (viewport[0] - 10 - left) as f32,
            10.,
        ],
        index,
    ))
}

/// Native 0x4a8a52: while an active XP status (0x40000 or 0x800000, not the ready
/// prompt 0x10) still has extra seconds, one block per remaining second is drawn from the
/// right: the extra time (hero attribute 22, 1017 case 0x16) minus the whole seconds since
/// activation. The art frame follows the extra total (1 green, 2 blue, 3 red); any other
/// total draws nothing. Positions are top-left corners; the native y is the screen height
/// minus 0x8c, raised here by the same 10 px as the bar.
pub fn blocks(extra: u32, since_active: Duration, viewport: [u32; 2]) -> Option<XpBlocks> {
    const BOTTOM: f32 = 140. + 10.;
    let frame = match extra {
        1 => 0,
        2 => 1,
        3 => 2,
        _ => return None,
    };
    let remaining = extra_remaining(extra, since_active);
    if remaining < 1 || viewport[0] < 150 || (viewport[1] as f32) < BOTTOM {
        return None;
    }
    let y = viewport[1] as f32 - BOTTOM;
    let first = viewport[0] as f32 - 150. + 35. * remaining as f32;
    Some((
        frame,
        (0..remaining)
            .map(|k| [first - 35. * k as f32, y])
            .collect(),
    ))
}

/// Whole extra seconds left of the active XP status (native 0x4a8a52): the attribute-22
/// total minus the whole seconds since activation. Positive for any total, even the ones
/// without block art, and it keeps the active indicator at its full position.
pub fn extra_remaining(extra: u32, since_active: Duration) -> i64 {
    i64::from(extra) - since_active.as_secs() as i64
}

/// Milliseconds of the 20 s active window the indicator shows (native 0x4db4ab argument):
/// `None` unless an active status (0x40000/0x800000) without the ready prompt (0x10) is
/// on. While extra-time blocks remain it is the full window; afterwards it is
/// `20000 - time since the (kill-extended) anchor`, and 50 once it runs out or would
/// exceed the window.
pub fn fire_remaining(
    flags: u64,
    extra: u32,
    since_active: Duration,
    since_anchor: Duration,
) -> Option<u32> {
    if flags & 0x20 != 0 || flags & 0x10 != 0 || flags & 0x84_0000 == 0 {
        return None;
    }
    if extra_remaining(extra, since_active) >= 1 {
        return Some(20_000);
    }
    let remaining = 20_000_i64 - since_anchor.as_millis().min(1_000_000) as i64;
    Some(if (50..=20_000).contains(&remaining) {
        remaining as u32
    } else {
        50
    })
}

/// Screen point of the `KOfire01` effect (native 0x4db4ab): it travels from x = 100 to the
/// right edge as the window runs out, at the bar's height (bar lift included).
pub fn fire_position(remaining: u32, viewport: [u32; 2]) -> Option<[f32; 2]> {
    const BOTTOM: u32 = 95;
    if viewport[0] <= 100 || viewport[1] < BOTTOM {
        return None;
    }
    let remaining = if (50..=20_000).contains(&remaining) {
        remaining
    } else {
        50
    };
    let x = u64::from(viewport[0] - 100) * u64::from(20_000 - remaining) / 20_000 + 100;
    Some([x as f32, (viewport[1] - BOTTOM) as f32])
}

pub fn palette(index: usize) -> [u8; 4] {
    let index = index.min(510);
    if index <= 255 {
        [index as u8, 255, 0, 255]
    } else {
        [255, (510 - index) as u8, 0, 255]
    }
}

#[cfg(test)]
#[path = "tests/xp_timer.rs"]
mod tests;
