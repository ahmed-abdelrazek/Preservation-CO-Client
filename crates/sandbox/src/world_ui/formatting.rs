use super::*;
/// Formats one chat message using native 5065 StrRes tags and segment colors (`0x47ac60` / `0x47b74e`).
pub(super) fn format_chat_segments(
    msg: &sandbox_net::state::ChatMessage,
) -> Vec<(String, [u8; 3])> {
    let text = msg.text.as_str();
    if (msg.channel == 2014 && (msg.sender.is_empty() || msg.sender == "SYSTEM"))
        || (msg.channel == 2005 && text.starts_with("[Tips]"))
    {
        let body = text.strip_prefix("[Tips]").unwrap_or(text);
        return vec![
            ("[Tips]".into(), [0, 255, 0]),
            (body.to_owned(), [255, 255, 100]),
        ];
    }
    let is_system =
        msg.channel == 2005 || msg.sender.eq_ignore_ascii_case("SYSTEM") || msg.sender.is_empty();
    let tag = match msg.channel {
        2005 => "[System]",
        2000 | 2007 if is_system => "[System]",
        2000 | 2007 => "[Talk]",
        2001 => "[Whisper]",
        2002 => "[Action]",
        2003 => "[Team]",
        2004 => "[Guild]",
        2006 => "[Spouse]",
        2008 => "[Yell]",
        2009 => "[Friend]",
        2010 | 2500 => "[Broadcast]",
        2011 => "[GM]",
        2013 => "[Ghost]",
        2014 => "[Service]",
        _ => "[System]",
    };
    let tag_color = [255, 0, 255];
    let body_color = [255, 255, 100];
    if is_system || msg.channel == 2002 {
        return vec![(tag.into(), tag_color), (text.to_owned(), body_color)];
    }
    let recipient = if msg.recipient.eq_ignore_ascii_case("ALLUSERS") {
        "All"
    } else {
        msg.recipient.as_str()
    };
    let mut out = Vec::with_capacity(6);
    out.push((tag.into(), tag_color));
    out.push((msg.sender.clone(), [220, 255, 220]));
    out.push((" speaks to ".into(), [255, 255, 255]));
    if !recipient.is_empty() {
        out.push((recipient.to_owned(), [220, 255, 220]));
        out.push((" : ".into(), [255, 255, 255]));
    } else {
        out.push((": ".into(), [255, 255, 255]));
    }
    out.push((text.to_owned(), body_color));
    out
}

pub(super) fn vertical_slice(
    src: &RgbaImage,
    size: [u32; 2],
    range: (u64, u64),
    top_down: bool,
) -> Option<(RgbaImage, i64)> {
    let (value, maximum) = range;
    if maximum == 0 || size[0] == 0 || size[1] == 0 || src.width() == 0 || src.height() == 0 {
        return None;
    }
    let h = (u128::from(value.min(maximum)) * u128::from(size[1]) / u128::from(maximum)) as u32;
    if h == 0 {
        return None;
    }
    let crop = if src.width() >= size[0] && src.height() >= size[1] {
        let y = if top_down { 0 } else { size[1] - h };
        image::imageops::crop_imm(src, 0, y, size[0], h).to_image()
    } else {
        let src_w = src.width().min(size[0]);
        let src_h = (u64::from(h) * u64::from(src.height()) / u64::from(size[1]))
            .clamp(1, u64::from(src.height())) as u32;
        let y = if top_down { 0 } else { src.height() - src_h };
        let sub = image::imageops::crop_imm(src, 0, y, src_w, src_h).to_image();
        if src_w == size[0] && src_h == h {
            sub
        } else {
            image::imageops::resize(&sub, size[0], h, image::imageops::FilterType::Nearest)
        }
    };
    let y_offset = if top_down { 0 } else { i64::from(size[1] - h) };
    Some((crop, y_offset))
}

pub(super) fn path_sub_menu_rect_for(
    main: [f32; 4],
    cat_idx: usize,
    child_count: usize,
    height: u32,
) -> [f32; 4] {
    let x = (main[0] - 170.0).max(8.0);
    let count = child_count.min(12);
    let h = 17.0 + count as f32 * 32.0 + 17.0;
    let raw_y = main[1] + 32.0 + cat_idx as f32 * 32.0;
    let y = raw_y.min((height as f32 - 92.0 - h).max(24.0)).max(24.0);
    [x, y, 170.0, h]
}
pub(super) fn path_tooltip_origin(
    size: [u32; 2],
    rect: [f32; 4],
    viewport_height: u32,
) -> [u32; 2] {
    let [width, height] = size;
    let x = (rect[0] - width as f32 - 8.0).max(4.0) as u32;
    let y = (rect[1] + 10.0)
        .max(0.0)
        .min(viewport_height.saturating_sub(height) as f32) as u32;
    [x, y]
}
/// Returns the fixed controls for the native Warehouse dialog (`[0-161]` / `Dialog18`).
pub(super) fn warehouse_base_buttons() -> [(Action, [f32; 4], &'static str); 6] {
    [
        (Action::BankAmount, [127.0, 152.0, 77.0, 16.0], ""),
        (
            Action::WithdrawMoney,
            [46.0, 119.0, 58.0, 20.0],
            "Button181",
        ),
        (
            Action::DepositMoney,
            [150.0, 119.0, 58.0, 20.0],
            "Button180",
        ),
        (Action::CloseTop, [241.0, 85.0, 14.0, 13.0], "Button5"),
        (Action::Close, [156.0, 413.0, 62.0, 20.0], "Button3"),
        (Action::Help, [44.0, 413.0, 46.0, 24.0], "Button4"),
    ]
}

/// Formats the skill EXP percentage line from current and required experience.
pub(super) fn format_skill_exp_line(experience: u32, need_exp: u32) -> String {
    format!(
        "EXP: {:.3}%",
        100. * f64::from(experience) / f64::from(need_exp)
    )
}

/// Conquer.exe 0x4cace8, StrRes.ini 100089..100091. This is a hint only.
pub(super) fn proficiency_hint(level: u16, hero_level: u8) -> String {
    if level <= u16::from(hero_level / 10) {
        "Weapon proficiency can be increased.".to_owned()
    } else if level < 12 {
        format!("You can increase it after level {}.", (level - 1) * 10)
    } else {
        format!("Attack +{}%", level - 12)
    }
}

pub(super) fn proficiency_hint_size(font: &fontdue::Font, text: &str) -> f32 {
    // Leave four pixels for italic overhang and the shadow in the 174px row.
    let width = crate::labels::width_at(font, text, 12.);
    12. * (170. / width).min(1.)
}

/// Formats the weapon proficiency EXP percentage line from current and required experience.
pub(super) fn format_proficiency_exp_line(experience: u32, required: Option<u32>) -> String {
    match required.filter(|&n| n > 0) {
        Some(n) => format!("EXP: {:.3}%", f64::from(experience) * 100. / f64::from(n)),
        None => "EXP: --".to_owned(),
    }
}

/// Formats the click-toggled HUD experience readout (`StrRes.ini` 100135 and 10020).
pub(super) fn format_level_exp_display(current: u64, maximum: u64) -> String {
    if maximum == 0 {
        "EXP: 0".to_owned()
    } else {
        format!("EXP: {:.3}%", current as f64 / maximum as f64 * 100.0)
    }
}

/// Formats the HUD experience bar tooltip line.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn format_level_exp_tooltip(current: u64, maximum: u64) -> String {
    if maximum == 0 {
        format!("EXP: {current} (maximum level)")
    } else {
        format!(
            "EXP: {:.3}% ({current} / {maximum})",
            current as f64 / maximum as f64 * 100.0
        )
    }
}
