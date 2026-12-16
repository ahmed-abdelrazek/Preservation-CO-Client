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
    assert_eq!(cells[2].rect, [100., 95., 30., 30.]);
    assert_eq!(cells[0].effect.as_deref(), Some("BlessFlag"));
}
#[test]
fn rank_follows_blessing_and_sharing_uses_both_values() {
    let t=StatusTips::parse(b"[Place]\n[18]\nType=2\nPriorityLevel=2\nEffect=BlessFlag\n[42]\nType=4\nPriorityLevel=1\nIcon=KnightIcon_w\n[32]\nType=3\nPriorityLevel=1\nEffect=BlessFlag-green\n[44]\nType=3\nPriorityLevel=1\nNum=%d~and~%d\nIcon=GuideBattleEffect\n");
    let now = Instant::now();
    let icons = [
        icon(32, 3, 0, now),
        icon(42, 4, 0, now),
        icon(18, 1, 5, now),
        icon(44, 3, 0, now),
    ];
    let shown = cells(&t, &icons, [0., 0.], now);
    assert_eq!(
        shown.iter().map(|c| c.id).collect::<Vec<_>>(),
        [18, 42, 44, 32]
    );
    let rows = lines(
        &t.tips[&44],
        &icons[3],
        now,
        Extra {
            expiry: None,
            training_points: 0,
            mentor_power: Some((282, 52)),
            nobility: None,
        },
    );
    assert!(rows.iter().any(|r| r.0 == "282 and 52"));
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
    assert_eq!(cells[2].rect, [0., 35., 30., 30.]);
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
    let remaining = lines(
        &t.tips[&19],
        &icon(19, 2, 61, now),
        now,
        Extra {
            expiry: None,
            training_points: 0,
            mentor_power: None,
            nobility: None,
        },
    );
    assert_eq!(remaining[1].0, "Remaining time: 01Min 01Sec");
    assert_eq!(remaining[1].1, [255, 255, 255]);
    // The expiry line needs the server calendar; without it only name and note remain.
    let none = lines(
        &t.tips[&18],
        &icon(18, 1, 5, now),
        now,
        Extra {
            expiry: None,
            training_points: 0,
            mentor_power: None,
            nobility: None,
        },
    );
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
    let some = lines(
        &t.tips[&18],
        &icon(18, 1, 5, now),
        now,
        Extra {
            expiry: Some(date),
            training_points: 0,
            mentor_power: None,
            nobility: None,
        },
    );
    assert_eq!(some[1].0, "Expired date: 2026/12/25/07");
    assert_eq!(format_commas(3_000_000), "3,000,000");
}
