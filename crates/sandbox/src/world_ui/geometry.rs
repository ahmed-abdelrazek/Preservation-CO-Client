use super::*;
pub(super) fn crop_opaque(image: &RgbaImage) -> RgbaImage {
    let (mut min_x, mut min_y, mut max_x, mut max_y) =
        (image.width(), image.height(), 0_u32, 0_u32);
    for (x, y, px) in image.enumerate_pixels() {
        if px[3] > 8 {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    if max_x >= min_x && max_y >= min_y {
        image::imageops::crop_imm(image, min_x, min_y, max_x - min_x + 1, max_y - min_y + 1)
            .to_image()
    } else {
        image.clone()
    }
}
/// Tooltip lines that actually carry text.
pub(super) fn visible_lines(
    lines: Vec<crate::item_catalog::TooltipLine>,
) -> Vec<crate::item_catalog::TooltipLine> {
    lines
        .into_iter()
        .filter(|line| !line.text.trim().is_empty())
        .collect()
}
pub(super) fn quality_effect(kind: u32, slot: u8) -> Option<&'static str> {
    // Inventory binder 0x43baa5 assigns effects 5 and 6 independently of grade.
    if slot == 0 {
        match kind {
            700_001..=700_063 => return Some("GoldenLight"),
            1_088_000..=1_088_002 | 1_100_003 | 1_100_006 | 1_100_009 => {
                return Some("YellowLight");
            }
            _ => {}
        }
    }
    if matches!(slot, 7 | 9) {
        return grade_effect(kind);
    }
    booth_quality_effect(kind)
}

// Seller and buyer controls only bind grades, even for inventory gems.
pub(super) fn booth_quality_effect(kind: u32) -> Option<&'static str> {
    if kind / 100_000 >= 10 || (700_000..=800_000).contains(&kind) {
        return None;
    }
    grade_effect(kind)
}

fn grade_effect(kind: u32) -> Option<&'static str> {
    match kind % 10 {
        9 => Some("FireLight"),
        8 => Some("RedLight"),
        7 => Some("BlueLight"),
        6 => Some("RoyalBlueLight"),
        _ => None,
    }
}
pub(super) fn proficiency_marks(level: u16) -> Vec<(&'static str, [i64; 2])> {
    // Native setters/drawing 0x46636e / 0x4663bd. The stock profile ends at 20.
    if level == 20 {
        return vec![("Weaponlevel20", [38, 4])];
    }
    if level > 20 {
        return Vec::new();
    }
    let fives = i64::from(level / 5);
    let mut marks: Vec<_> = (0..fives).map(|i| ("Weaponlevel5", [i * 26, 4])).collect();
    for i in 0..i64::from(level % 5) {
        marks.push(("Weaponlevel1", [fives * 24 + i % 2 * 14, i / 2 * 16]));
    }
    marks
}
pub(super) fn reference_rect(viewport: [f32; 2]) -> [f32; 4] {
    let scale = (viewport[0] / 1024.0)
        .min(viewport[1] / 768.0)
        .clamp(0.0, 1.0);
    [
        (viewport[0] - 1024.0 * scale) * 0.5,
        viewport[1] - logical_height(viewport) as f32 * scale,
        1024.0 * scale,
        logical_height(viewport) as f32 * scale,
    ]
}
pub(super) fn placed_rect(
    panel: Option<Panel>,
    inventory: bool,
    width: u32,
    action: Action,
    mut r: [f32; 4],
) -> [f32; 4] {
    let gutter = (width.saturating_sub(1024) / 2) as f32;
    if matches!(
        action,
        Action::MarketBackground
            | Action::Guide(_)
            | Action::TeamSelect(_)
            | Action::TeamWhisper(_)
            | Action::TeamKick(_)
            | Action::TeamFollow
            | Action::TeamOptionsToggle
            | Action::TeamForbidJoin
            | Action::TeamCloseMoney
            | Action::TeamCloseItem
            | Action::TeamCreate
            | Action::TeamJoin
            | Action::TeamLeave
            | Action::TeamInvite
            | Action::TeamDismiss
            | Action::LockSlot
            | Action::LockSubmit
            | Action::LockClose
            | Action::Contribution(_)
            | Action::PromptAccept
            | Action::PromptDecline
            | Action::ConfirmDrop
            | Action::CancelDrop
            | Action::PartnerTimer(_)
            | Action::TrialPage(_)
            | Action::UnlockItem(_)
            | Action::TeamAuto
            | Action::UnlockPage(_)
            | Action::TrialCheck(..)
            | Action::CancelUnlock(_)
            | Action::PartnerDelete(_)
            | Action::TradeScroll(..)
            | Action::TradeItem(..)
            | Action::TradeSilverFocus
            | Action::TradeEmoneyFocus
            | Action::TradeAccept
            | Action::TradeConfirm
            | Action::TradeClose
            | Action::BoothScroll(_)
            | Action::BoothListing(_)
            | Action::BoothBuy(_)
            | Action::BoothRemove(_)
            | Action::BoothHide
            | Action::BoothClose
            | Action::BoothHawk
            | Action::BoothHawkFocus
            | Action::BoothHawkSubmit
            | Action::BoothAgree
            | Action::BoothPriceMode(_)
            | Action::BoothPriceConfirm
            | Action::BoothPriceCancel
            | Action::BoothOpen
    ) || panel == Some(Panel::Guild)
        && matches!(
            action,
            Action::Close
                | Action::CloseTop
                | Action::Help
                | Action::GuildDonateFocus
                | Action::GuildInvite
                | Action::GuildBulletinFocus
                | Action::GuildBulletinSave
                | Action::GuildMembersToggle
                | Action::GuildJoin
                | Action::GuildLeave
                | Action::GuildStatus
                | Action::GuildRead
                | Action::GuildEdit
                | Action::GuildAllies
                | Action::GuildEnemies
                | Action::GuildPage(_)
                | Action::GuildRow(_)
                | Action::GuildKick
        )
        || panel == Some(Panel::Furniture)
            && matches!(
                action,
                Action::LayFurniture
                    | Action::RemoveFurniture
                    | Action::Help
                    | Action::Close
                    | Action::CloseTop
            )
        || matches!(panel, Some(Panel::Trade | Panel::Booth)) && action == Action::Help
        || panel == Some(Panel::Team) && matches!(action, Action::Close | Action::Help)
        || panel == Some(Panel::Friends)
            && r[0] < 450.
            && matches!(
                action,
                Action::FriendTab(_)
                    | Action::FriendAdd
                    | Action::FriendWhisper(_)
                    | Action::CheckContact(_)
                    | Action::FriendDelete(_)
                    | Action::ContactPage(_)
                    | Action::Close
                    | Action::Help
                    | Action::FriendRow(_)
                    | Action::CloseFriendInfo
            )
    {
        return r;
    }
    if matches!(
        action,
        Action::CloseBattlePower
            | Action::PowerDetails(_)
            | Action::PowerDetailsHelp
            | Action::ClosePowerDetails
            | Action::BattleHelp
            | Action::StatusIcon(_)
            | Action::ChatSlider
            | Action::CheckBroadcast
            | Action::Communication(_)
            | Action::PathFinding
            | Action::PathCategory(_)
            | Action::PathSub(_)
            | Action::InspectPower
            | Action::InspectPowerHelp
            | Action::InspectHelp
            | Action::InspectBackground
            | Action::CloseInspect
            | Action::InspectedItem(_)
    ) {
        return r;
    }
    if matches!(
        action,
        Action::TraySkill(_)
            | Action::TrayPage(_)
            | Action::Revive
            | Action::ReviveHere
            | Action::RestoreAppearance(_)
    ) {
        r[0] += width.saturating_sub(1024) as f32;
        return r;
    }
    let left = matches!(
        panel,
        Some(
            Panel::Status
                | Panel::Equipment
                | Panel::Skills
                | Panel::Proficiencies
                | Panel::Shop(_)
                | Panel::Warehouse(_)
                | Panel::Improve
                | Panel::Embed(_)
                | Panel::Enchant
                | Panel::CraftItems
                | Panel::Compose
        )
    ) && r[0] < 272.0
        && r[1] < 503.0;
    r[0] += if left {
        0.0
    } else if inventory && r[0] >= 754.0 && r[1] < 503.0 {
        width.saturating_sub(1024) as f32
    } else {
        gutter
    };
    r
}
/// HUD pixels the status panel is raised above StatusTips.ini's `PannelOffsetY`,
/// leaving room above it for the build banner and up to three [System] notices.
pub(super) const STATUS_PANEL_LIFT: f32 = 20.0;
pub fn viewport_rect(viewport: [f32; 2]) -> [f32; 4] {
    let r = reference_rect(viewport);
    [0.0, r[1], viewport[0], r[3]]
}
pub(super) fn logical_width(viewport: [f32; 2]) -> u32 {
    let r = reference_rect(viewport);
    if r[2] <= 0.0 {
        1024
    } else {
        (viewport[0] * 1024.0 / r[2]).ceil().clamp(1024.0, 8192.0) as u32
    }
}
pub(super) fn spouse_label(name: &str) -> &str {
    if name.trim().is_empty() || matches!(name.trim(), "None" | "NONE" | "无" | "無") {
        "--"
    } else {
        name
    }
}
pub(super) fn balance_text(value: String) -> String {
    crate::currency::text(value)
}
pub(super) fn gauge_crop(src: &RgbaImage, current: u64, maximum: u64) -> Option<[u32; 4]> {
    if maximum == 0 {
        return None;
    }
    // Native SetImageSize uses 74 rows, including authored transparent padding.
    let bottom = src.height().min(74);
    let h = (bottom as f64 * (current as f64 / maximum as f64).clamp(0.0, 1.0)) as u32;
    (h > 0).then_some([0, bottom - h, src.width(), h])
}
pub(super) fn logical_height(viewport: [f32; 2]) -> u32 {
    let scale = (viewport[0] / 1024.0)
        .min(viewport[1] / 768.0)
        .clamp(0.0, 1.0);
    if scale <= 0.0 {
        768
    } else {
        (viewport[1] / scale).ceil().clamp(768.0, 8192.0) as u32
    }
}
pub(super) fn inside(p: [f32; 2], r: [f32; 4]) -> bool {
    p[0] >= r[0] && p[1] >= r[1] && p[0] < r[0] + r[2] && p[1] < r[1] + r[3]
}
pub(super) fn selection_border(image: &mut RgbaImage, r: [f32; 4]) {
    border_rgba(image, r, image::Rgba([255, 220, 70, 255]));
}
pub(super) fn border_rgba(image: &mut RgbaImage, r: [f32; 4], color: image::Rgba<u8>) {
    let [x, y, w, h] = r.map(|v| v.max(0.0) as u32);
    if w == 0 || h == 0 {
        return;
    }
    for px in x..x.saturating_add(w).min(image.width()) {
        for py in [y, y.saturating_add(h - 1)] {
            if py < image.height() {
                image.put_pixel(px, py, color);
            }
        }
    }
    for py in y..y.saturating_add(h).min(image.height()) {
        for px in [x, x.saturating_add(w - 1)] {
            if px < image.width() {
                image.put_pixel(px, py, color);
            }
        }
    }
}
pub(crate) fn footer_top(viewport: [f32; 2]) -> f32 {
    let [_, y, _, height] = reference_rect(viewport);
    let rows = logical_height(viewport);
    y + footer_band(logical_width(viewport), rows)[1] * height / rows as f32
}
pub(super) fn footer_band(width: u32, height: u32) -> [f32; 4] {
    [
        -(width as f32 - 1024.0) * 0.5,
        (height - 73) as f32,
        width as f32,
        73.0,
    ]
}
pub(super) fn above_footer_hit(p: [f32; 2], extra: f32) -> bool {
    inside(p, [0.0, 627.0 + extra, 96.0, 141.0])
        || Entry::ALL.iter().any(|entry| {
            let mut rect = entry.bounds();
            rect[1] += extra;
            inside(p, rect)
        })
}
pub(super) fn tooltip_skill_id(action: Action, selected_skill: Option<u16>) -> Option<u16> {
    match action {
        Action::TraySkill(id) | Action::SelectSkill(id) => Some(id),
        Action::SkillTray => selected_skill,
        _ => None,
    }
}
pub(super) fn footer_backing(reference: &RgbaImage, width: u32) -> RgbaImage {
    let height = reference.height();
    let mut image = RgbaImage::new(width, height);
    let left = i64::from((width - 1024) / 2);
    let top = height - 73;
    // Continue the actual, composed right edge, including its gold trim.
    // Preserve every row; reflecting at the repeat boundaries makes adjoining
    // pixels identical instead of introducing square crop seams. The clean
    // final 32 columns contain neither the logo lettering nor any controls.
    for y in top..height {
        for x in 0..width {
            let phase = (i64::from(x) - left - 992).rem_euclid(64) as u32;
            let sx = 992 + if phase < 32 { phase } else { 63 - phase };
            image.put_pixel(x, y, *reference.get_pixel(sx, y));
        }
    }
    image
}
pub(super) fn exposed_gauge_rim(atlas: &RgbaImage) -> RgbaImage {
    // Only the six missing columns belong outside the original window edge.
    // The wider right strip also contains the rectangular panel/hotkey joint;
    // do not reflect that joint over the original left-side ornament.
    let source = image::imageops::crop_imm(atlas, 94, 156, 6, 100).to_image();
    let mut rim = image::imageops::flip_horizontal(&source);
    for (x, y, pixel) in rim.enumerate_pixels_mut() {
        let dx = (52.0 - x as f32) / 52.0;
        let dy = (668.0 + y as f32 - 724.0) / 49.0;
        let coverage = ((1.0 - (dx * dx + dy * dy).sqrt()) * 49.0 + 0.5).clamp(0.0, 1.0);
        pixel[3] = (pixel[3] as f32 * coverage) as u8;
    }
    rim
}
