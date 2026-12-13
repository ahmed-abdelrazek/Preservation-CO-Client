//! Native HUD, status and settings art. Shares one transform with pointer picking.
use crate::{
    assets::{Assets, Result},
    character::Character,
};
use image::RgbaImage;
use sandbox_data::ini::SectionCatalog;
use std::{collections::HashMap, path::PathBuf, sync::Arc};

use crate::enums::world_ui::DragSource;
pub use crate::enums::world_ui::{Action, Command, Entry, Panel};
impl Entry {
    const ALL: [Self; 4] = [Self::Help, Self::Mall, Self::Mentor, Self::ItemLock];
    fn artwork(self) -> &'static str {
        match self {
            Self::Help => "Button490",
            Self::Mall => "EmoneyShopON",
            Self::Mentor => "btn-dssy",
            Self::ItemLock => "EquipTie_TieLockBtn",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Help => "Help",
            Self::Mall => "Shopping Mall",
            Self::Mentor => "Mentor Reward",
            Self::ItemLock => "Item Lock",
        }
    }
    fn bounds(self) -> [f32; 4] {
        match self {
            Self::Help => [110., 663., 15., 32.],
            Self::Mall => [132., 653., 40., 40.],
            Self::Mentor => [165., 639., 53., 53.],
            Self::ItemLock => [223., 654., 53., 40.],
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AutoPathTarget {
    pub pos: [u16; 2],
    pub npc_id: u32,
    pub radius: u16,
    pub title: String,
}
pub struct Preferences {
    pub bindings: [u8; 5],
    pub music: f32,
    pub sound: f32,
    pub show_names: bool,
    pub counter: bool,
}
struct Allocation {
    expected: [u64; 5],
}
impl Allocation {
    fn acknowledged(&self, remaining: Option<u64>) -> bool {
        remaining.is_some_and(|points| points <= self.expected[4])
    }
    fn reserve(&mut self, points: [u8; 4]) {
        for (value, points) in self.expected[..4].iter_mut().zip(points) {
            *value = value.saturating_add(u64::from(points));
        }
        self.expected[4] =
            self.expected[4].saturating_sub(points.iter().map(|p| u64::from(*p)).sum());
    }
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            bindings: *b"ICEOR",
            music: 1.0,
            sound: 1.0,
            show_names: true,
            counter: true,
        }
    }
}
impl Preferences {
    fn validate(&mut self) {
        if self.bindings.iter().any(|b| !b.is_ascii_uppercase())
            || self
                .bindings
                .iter()
                .enumerate()
                .any(|(i, b)| self.bindings[..i].contains(b))
        {
            self.bindings = *b"ICEOR";
        }
        self.music = if self.music.is_finite() {
            self.music.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.sound = if self.sound.is_finite() {
            self.sound.clamp(0.0, 1.0)
        } else {
            1.0
        };
    }
}
pub struct View {
    xp_dismissed: bool,
    xp_row_logged: Option<bool>,
    skills_open: bool,
    /// Category and page of the Skills tab. The Weapons tab keeps its own (weapons).
    skills: Browse,
    skills_defaulted: bool,
    weapons: Browse,
    tray_pages: [usize; 3],
    pub selected_skill: Option<u16>,
    /// Weapon row chosen by a click; hovering never changes the shown info.
    pub selected_proficiency: Option<u32>,
    /// Skill whose description the Skills tab shows. Any skill can be inspected by a
    /// click; only usable ones also become the active skill (`selected_skill`).
    pub viewed_skill: Option<u16>,
    pub(crate) magic: Arc<sandbox_data::magic::Catalog>,
    /// Native attacker reaction delays (`ini/ActionDelay.ini`); empty when unreadable.
    pub(crate) action_delay: Arc<sandbox_data::action_delay::Table>,
    pub(crate) status_effects: Arc<sandbox_data::status_effect::Catalog>,
    status_tips: Arc<sandbox_data::status_tips::StatusTips>,
    status_tick: u64,
    status_epoch: std::time::Instant,
    clock: sandbox_net::telemetry::Snapshot,
    proficiency_names: HashMap<u32, String>,
    proficiency_exp: HashMap<u16, u32>,
    pub hotbar: crate::hotbar::Bar,
    activation: Option<(usize, std::time::Instant)>,
    actions_open: bool,
    bag: crate::inventory_slots::Slots,
    drag: Option<Drag>,
    cursor: [f32; 2],
    slot_key: String,
    slot_revision: u64,
    slot_frames: Vec<SlotFrames>,
    last_item_click: Option<(u32, std::time::Instant)>,
    experience: sandbox_data::experience::Table,
    portrait_key: String,
    portrait: Option<RgbaImage>,
    battle_power: bool,
    binding_edit: Option<usize>,
    allocation: Option<Allocation>,
    pub catalog: crate::item_catalog::Catalog,
    inventory: bool,
    selected_item: Option<(u32, u64)>,
    selected_offer: Option<u32>,
    selected_stored: Option<u32>,
    bank_amount: String,
    bank_focus: bool,
    chat_after: u64,
    chat_lines: usize,
    broadcasts_open: bool,
    path_open: bool,
    path_category: Option<usize>,
    current_map: u32,
    map_destinations: sandbox_data::map_destination::Catalog,
    pub running: bool,
    pub minimap_visible: bool,
    pub inspect_mode: bool,
    pub screen_move: bool,
    local_notices: Vec<sandbox_net::state::SystemNotice>,
    local_notice_sequence: u64,
    notice_flash_tick: u64,
    notice_count: usize,
    shop_page: usize,
    repair: bool,
    drop_confirmation: Option<(u32, u64)>,
    purchase: Option<crate::purchase::Purchase>,

    vitals: crate::vitals::Catalog,
    width: u32,
    height: u32,
    art: HashMap<String, Vec<RgbaImage>>,
    cp_shop_width: u32,
    gui: SectionCatalog,
    font: Arc<fontdue::Font>,
    number_font: Arc<fontdue::Font>,
    count_b: [Option<RgbaImage>; 10],
    professions: HashMap<u8, String>,
    pub panel: Option<Panel>,
    pub preferences: Preferences,
    prefs_path: PathBuf,
    pub status: Option<sandbox_net::state::Snapshot>,
    pub pressed: Option<Action>,
    hover: Option<Action>,
    details: bool,
    revision: u64,
    cache: Option<(u64, RgbaImage)>,
    underlay: Option<RgbaImage>,
    foreground: Option<RgbaImage>,
    /// Set once the GPU path drives this UI: tooltips and carried icons then
    /// follow the pointer as separate quads instead of being baked into the
    /// composed HUD (headless exports keep the baked path).
    gpu_pointer: bool,
    tooltip: Option<(RgbaImage, [f32; 4])>,
}
struct Drag {
    source: DragSource,
    origin: [f32; 2],
    active: bool,
    latched: bool,
}

impl DragSource {
    fn icon(&self) -> (u32, u16) {
        match self {
            Self::Shortcut { binding, .. } => match binding {
                crate::hotbar::Binding::Social(_) => (0, 0),
                crate::hotbar::Binding::Consumable(kind) => (*kind, 3),
            },
            Self::Owned(i) => (i.kind, i.color),
            Self::Offer { kind, .. } => (*kind, 3),
            Self::Stored { item, .. } => (item.kind, item.color()),
        }
    }
}
pub struct SlotFrames {
    pub rect: [f32; 4],
    pub frames: Vec<RgbaImage>,
}
pub struct GpuLayers<'a> {
    pub xp_bar: Option<([f32; 4], usize)>,
    /// Extra-time blocks of the active XP status: art, frame and top-left corners.
    pub xp_blocks: (&'a [RgbaImage], Option<crate::xp_timer::XpBlocks>),
    pub image: &'a RgbaImage,
    pub foreground: Option<&'a RgbaImage>,
    /// Hover tooltip and its HUD-space origin. The image only changes with
    /// `revision`; pointer movement just moves the quad.
    pub tooltip: Option<(&'a RgbaImage, [f32; 2])>,
    /// Carried item/action icon: stable texture key, art and HUD-space origin.
    pub drag: Option<(String, &'a RgbaImage, [f32; 2])>,
    pub revision: u64,
    pub equipment: Option<(&'a [SlotFrames], u64)>,
    pub item_use: (&'a [RgbaImage], Option<(usize, [f32; 4])>),
    /// Status-panel 3D effects and their cells in HUD space.
    pub status_effects: Vec<(String, [f32; 4])>,
}
/// Outcome of clicking a skill in the Status Skills tab as `(view, activate)`:
/// every known skill can be inspected, only a usable one is also activated.
fn skill_click(known: bool, usable: bool) -> (bool, bool) {
    (known, known && usable)
}
/// Category and page of one Status-window list tab. The Skills and Weapons tabs
/// each own one, so choosing a category in one never changes the other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Browse {
    category: u8,
    page: usize,
}
impl Browse {
    fn choose(&mut self, category: u8) {
        self.category = category;
        self.page = 0;
    }
    /// Next/previous page of a list of `count` rows, six per page.
    fn turn(&mut self, next: bool, count: usize) {
        let pages = count.saturating_sub(1) / 6;
        self.page = if next {
            (self.page + 1).min(pages)
        } else {
            self.page.saturating_sub(1)
        };
    }
}
/// The Skills tab opens on the physical-skill category (2); only Taoists
/// (professions 100..=145, as in `character.rs`) start on magic (0).
fn default_skill_category(profession: Option<u8>) -> u8 {
    if profession.is_some_and(|p| (100..=145).contains(&p)) {
        0
    } else {
        2
    }
}
/// Skill, weapon, and status-icon controls keep the normal cursor, like
/// inventory items; other tab controls (categories, page arrows) keep the hand.
fn keeps_normal_cursor(action: Action) -> bool {
    matches!(
        action,
        Action::SelectSkill(_) | Action::Proficiency(_) | Action::StatusIcon(_)
    )
}
fn crop_opaque(image: &RgbaImage) -> RgbaImage {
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
fn visible_lines(
    lines: Vec<crate::item_catalog::TooltipLine>,
) -> Vec<crate::item_catalog::TooltipLine> {
    lines
        .into_iter()
        .filter(|line| !line.text.trim().is_empty())
        .collect()
}
fn quality_effect(kind: u32, slot: u8) -> Option<&'static str> {
    // Native equipment binding 0x43efc6; slots 7/9 bypass the family filter.
    if !matches!(slot, 7 | 9) && (kind / 100_000 >= 10 || (700_000..=800_000).contains(&kind)) {
        return None;
    }
    match kind % 10 {
        9 => Some("FireLight"),
        8 => Some("RedLight"),
        7 => Some("BlueLight"),
        6 => Some("RoyalBlueLight"),
        _ => None,
    }
}
fn proficiency_marks(level: u16) -> Vec<(&'static str, [i64; 2])> {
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
fn reference_rect(viewport: [f32; 2]) -> [f32; 4] {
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
fn placed_rect(
    panel: Option<Panel>,
    inventory: bool,
    width: u32,
    action: Action,
    mut r: [f32; 4],
) -> [f32; 4] {
    let gutter = (width.saturating_sub(1024) / 2) as f32;
    if matches!(
        action,
        Action::CloseBattlePower
            | Action::BattleHelp
            | Action::StatusIcon(_)
            | Action::ChatSlider
            | Action::CheckBroadcast
            | Action::CloseBroadcast
            | Action::PathFinding
            | Action::PathCategory(_)
            | Action::PathSub(_)
            | Action::CloseInspect
            | Action::InspectedItem(_)
    ) {
        return r;
    }
    if matches!(action, Action::TraySkill(_) | Action::TrayPage(_)) {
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
const STATUS_PANEL_LIFT: f32 = 20.0;
pub fn viewport_rect(viewport: [f32; 2]) -> [f32; 4] {
    let r = reference_rect(viewport);
    [0.0, r[1], viewport[0], r[3]]
}
fn logical_width(viewport: [f32; 2]) -> u32 {
    let r = reference_rect(viewport);
    if r[2] <= 0.0 {
        1024
    } else {
        (viewport[0] * 1024.0 / r[2]).ceil().clamp(1024.0, 8192.0) as u32
    }
}
fn spouse_label(name: &str) -> &str {
    if name.trim().is_empty() || matches!(name.trim(), "None" | "NONE" | "无" | "無") {
        "--"
    } else {
        name
    }
}
fn balance_text(value: String) -> String {
    crate::currency::text(value)
}
fn gauge_crop(src: &RgbaImage, current: u64, maximum: u64) -> Option<[u32; 4]> {
    if maximum == 0 {
        return None;
    }
    // Native SetImageSize uses 74 rows, including authored transparent padding.
    let bottom = src.height().min(74);
    let h = (bottom as f64 * (current as f64 / maximum as f64).clamp(0.0, 1.0)) as u32;
    (h > 0).then_some([0, bottom - h, src.width(), h])
}
fn logical_height(viewport: [f32; 2]) -> u32 {
    let scale = (viewport[0] / 1024.0)
        .min(viewport[1] / 768.0)
        .clamp(0.0, 1.0);
    if scale <= 0.0 {
        768
    } else {
        (viewport[1] / scale).ceil().clamp(768.0, 8192.0) as u32
    }
}
fn inside(p: [f32; 2], r: [f32; 4]) -> bool {
    p[0] >= r[0] && p[1] >= r[1] && p[0] < r[0] + r[2] && p[1] < r[1] + r[3]
}
fn selection_border(image: &mut RgbaImage, r: [f32; 4]) {
    border_rgba(image, r, image::Rgba([255, 220, 70, 255]));
}
fn border_rgba(image: &mut RgbaImage, r: [f32; 4], color: image::Rgba<u8>) {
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
fn footer_band(width: u32, height: u32) -> [f32; 4] {
    [
        -(width as f32 - 1024.0) * 0.5,
        (height - 73) as f32,
        width as f32,
        73.0,
    ]
}
fn above_footer_hit(p: [f32; 2], extra: f32) -> bool {
    inside(p, [0.0, 627.0 + extra, 96.0, 141.0])
        || Entry::ALL.iter().any(|entry| {
            let mut rect = entry.bounds();
            rect[1] += extra;
            inside(p, rect)
        })
}
fn tooltip_skill_id(action: Action, selected_skill: Option<u16>) -> Option<u16> {
    match action {
        Action::TraySkill(id) | Action::SelectSkill(id) => Some(id),
        Action::SkillTray => selected_skill,
        _ => None,
    }
}
fn footer_backing(reference: &RgbaImage, width: u32) -> RgbaImage {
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
fn exposed_gauge_rim(atlas: &RgbaImage) -> RgbaImage {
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
/// Formats one chat message using native 5065 StrRes tags and segment colors (`0x47ac60` / `0x47b74e`).
fn format_chat_segments(msg: &sandbox_net::state::ChatMessage) -> Vec<(String, [u8; 3])> {
    let text = msg.text.as_str();
    if msg.channel == 2014 || (msg.channel == 2005 && text.starts_with("[Tips]")) {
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

fn vertical_slice(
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

fn path_sub_menu_rect_for(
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
fn path_tooltip_origin(size: [u32; 2], rect: [f32; 4], viewport_height: u32) -> [u32; 2] {
    let [width, height] = size;
    let x = (rect[0] - width as f32 - 8.0).max(4.0) as u32;
    let y = (rect[1] + 10.0)
        .max(0.0)
        .min(viewport_height.saturating_sub(height) as f32) as u32;
    [x, y]
}
/// Returns the fixed controls for the native Warehouse dialog (`[0-161]` / `Dialog18`).
fn warehouse_base_buttons() -> [(Action, [f32; 4], &'static str); 8] {
    [
        (Action::BankAmount, [127.0, 152.0, 77.0, 16.0], ""),
        (Action::DepositMoney, [46.0, 119.0, 58.0, 20.0], "Button180"),
        (
            Action::WithdrawMoney,
            [150.0, 119.0, 58.0, 20.0],
            "Button181",
        ),
        (Action::CloseTop, [241.0, 85.0, 14.0, 13.0], "Button5"),
        (Action::Close, [156.0, 413.0, 62.0, 20.0], "Button3"),
        (Action::Help, [44.0, 413.0, 46.0, 24.0], "Button4"),
        (Action::ShopPrevious, [232.0, 352.0, 17.0, 17.0], ""),
        (Action::ShopNext, [232.0, 386.0, 17.0, 17.0], ""),
    ]
}

/// Returns the Help notice string for the active panel.
fn help_notice(panel: Option<Panel>) -> &'static str {
    if matches!(panel, Some(Panel::Warehouse(_))) {
        "Right-click or drag items between your inventory and warehouse to store or withdraw them. Enter an amount to deposit or withdraw silver."
    } else {
        "Status shows values received from the server. Music and Sound adjust volume; Show Name toggles world names. Click outside a window to continue moving."
    }
}

/// Formats the skill EXP percentage line from current and required experience.
fn format_skill_exp_line(experience: u32, need_exp: u32) -> String {
    format!(
        "EXP: {:.3}%",
        100. * f64::from(experience) / f64::from(need_exp)
    )
}

/// Formats the weapon proficiency EXP percentage line from current and required experience.
fn format_proficiency_exp_line(experience: u32, required: Option<u32>) -> String {
    match required.filter(|&n| n > 0) {
        Some(n) => format!("EXP: {:.3}%", f64::from(experience) * 100. / f64::from(n)),
        None => "EXP: --".to_owned(),
    }
}

/// Formats the HUD experience bar tooltip line.
fn format_level_exp_tooltip(current: u64, maximum: u64) -> String {
    if maximum == 0 {
        format!("EXP: {current} (maximum level)")
    } else {
        format!(
            "EXP: {:.3}% ({current} / {maximum})",
            current as f64 / maximum as f64 * 100.0
        )
    }
}
mod exports;
mod input;
mod layout;
mod load;
mod render;
mod render_compose;

#[cfg(test)]
#[path = "../tests/world_ui.rs"]
mod tests;
