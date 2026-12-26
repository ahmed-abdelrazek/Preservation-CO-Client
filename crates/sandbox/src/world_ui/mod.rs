//! Native HUD, status and settings art. Shares one transform with pointer picking.
use crate::{
    assets::{Assets, Result},
    character::Character,
};
use image::RgbaImage;
use sandbox_data::ini::SectionCatalog;
use std::{collections::HashMap, path::PathBuf, sync::Arc};

use crate::enums::world_ui::DragSource;
use crate::enums::world_ui::PowerPage;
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
// Conquer 0x455121 gives both 92-pixel tracks 80 pixels of thumb travel.
const VOLUME_TRAVEL: f32 = 80.0;
const DISPLAY_ROWS: u32 = 56;
const FPS_TRACK_X: f32 = 420.;
const FPS_TRAVEL: f32 = 168.;
const FPS_CAPS: [u32; 8] = [30, 60, 70, 90, 120, 144, 165, 240];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameSettings {
    pub vsync: bool,
    unlimited: bool,
    index: usize,
}

impl FrameSettings {
    fn load(value: &serde_json::Value) -> Self {
        let saved = value["fps_limit"].as_u64();
        Self {
            vsync: value["vsync"].as_bool().unwrap_or(true),
            unlimited: value["unlimited"].as_bool().unwrap_or(true),
            index: FPS_CAPS
                .iter()
                .position(|&fps| Some(u64::from(fps)) == saved)
                .unwrap_or_else(|| FPS_CAPS.iter().position(|&fps| fps == 144).unwrap()),
        }
    }

    pub fn limit(self) -> Option<u32> {
        (!self.unlimited).then_some(FPS_CAPS[self.index])
    }

    fn thumb(self) -> f32 {
        FPS_TRACK_X + FPS_TRAVEL * self.index as f32 / (FPS_CAPS.len() - 1) as f32
    }

    fn select(&mut self, x: f32) {
        let fraction = ((x - FPS_TRACK_X - 6.) / FPS_TRAVEL).clamp(0., 1.);
        self.index = (fraction * (FPS_CAPS.len() - 1) as f32).round() as usize;
        self.unlimited = false;
    }
}

pub struct Preferences {
    pub frames: FrameSettings,
    pub bindings: [u8; 5],
    pub music: f32,
    pub music_enabled: bool,
    pub sound: f32,
    pub show_names: bool,
    pub full_shadow: bool,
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
            frames: FrameSettings::load(&serde_json::Value::Null),
            music: 1.0,
            music_enabled: true,
            sound: 1.0,
            show_names: true,
            full_shadow: false,
            counter: true,
        }
    }
}
impl Preferences {
    pub fn music_level(&self) -> f32 {
        if self.music_enabled { self.music } else { 0.0 }
    }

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
mod furniture;
mod help;
pub(crate) mod prompt;
pub struct View {
    help_pages: HashMap<u8, help::Page>,
    xp_dismissed: bool,
    xp_row_logged: Option<bool>,
    exp_visible: bool,
    exp_gain: Option<(u64, std::time::Instant)>,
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
    pub(crate) flying_objects: Arc<crate::actors::FlyingObjects>,
    /// Native attacker reaction delays (`ini/ActionDelay.ini`); empty when unreadable.
    pub(crate) action_delay: Arc<sandbox_data::action_delay::Table>,
    pub(crate) weapon_effects: Arc<sandbox_data::weapon_effect::Catalog>,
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
    pk_menu_open: bool,
    bag: crate::inventory_slots::Slots,
    drag: Option<Drag>,
    cursor: [f32; 2],
    slot_key: String,
    slot_revision: u64,
    slot_frames: Vec<SlotFrames>,
    last_item_click: Option<(u32, std::time::Instant)>,
    experience: sandbox_data::experience::Table,
    #[cfg_attr(not(any(test, feature = "dev-checks")), allow(dead_code))]
    portrait_key: String,
    portrait: Option<RgbaImage>,
    battle_power: bool,
    power_page: Option<PowerPage>,
    binding_edit: Option<usize>,
    allocation: Option<Allocation>,
    pub catalog: crate::item_catalog::Catalog,
    pub inventory: bool,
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
    notices: NoticeState,
    pub social_ui: social_panels::SocialUiState,
    pub text_encoding: sandbox_net::profile::TextEncoding,
    pub craft_ui: crafting::CraftUiState,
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
    no_jump_forms: std::collections::HashSet<u32>,
    font: Arc<fontdue::Font>,
    number_font: Arc<fontdue::Font>,
    status_digits: [Option<RgbaImage>; 10],
    inspection_digits: [Option<RgbaImage>; 10],
    professions: HashMap<u8, String>,
    pub panel: Option<Panel>,
    pub preferences: Preferences,
    refresh_hz: Option<u32>,
    prefs_path: PathBuf,
    pub status: Option<sandbox_net::state::Snapshot>,
    pub pressed: Option<Action>,
    hover: Option<Action>,
    details: bool,
    revision: u64,
    render_cache: RenderCache,
    /// Set once the GPU path drives this UI: tooltips and carried icons then
    /// follow the pointer as separate quads instead of being baked into the
    /// composed HUD (headless exports keep the baked path).
    gpu_pointer: bool,
    /// A potion was refused locally and `error.wav` has not played yet.
    refused: std::cell::Cell<bool>,
}
#[derive(Default)]
struct RenderCache {
    image: Option<(u64, RgbaImage)>,
    underlay: Option<RgbaImage>,
    foreground: Option<RgbaImage>,
    communication: Option<RgbaImage>,
    tooltip: Option<(RgbaImage, [f32; 4])>,
}
#[derive(Default)]
struct NoticeState {
    local: Vec<sandbox_net::state::SystemNotice>,
    sequence: u64,
    rows: Vec<(String, bool, [u8; 3])>,
    strip: Option<Arc<RgbaImage>>,
    gm_key: Option<(u64, u32, u32, [u8; 3], u64)>,
    gm_strip: Option<(Arc<RgbaImage>, f32)>,
    revive_locked: bool,
    restore_visible: bool,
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
                crate::hotbar::Binding::Social(_) | crate::hotbar::Binding::Skill(_) => (0, 0),
                crate::hotbar::Binding::Consumable(kind) => (*kind, 3),
            },
            Self::FooterSkill(_) => unreachable!("footer skills use Magic.Ani"),
            Self::Owned(i) => (i.kind, i.color),
            Self::Offer { kind, .. } => (*kind, 3),
            Self::Stored { item, .. } => (item.kind, item.color()),
        }
    }
}
pub struct SlotFrames {
    pub modal: bool,
    pub rect: [f32; 4],
    pub frames: Vec<RgbaImage>,
}
pub struct GpuLayers<'a> {
    pub notices: Option<&'a Arc<RgbaImage>>,
    pub gm_notice: Option<(&'a Arc<RgbaImage>, f32)>,
    pub xp_bar: Option<([f32; 4], usize)>,
    /// Extra-time blocks of the active XP status: art, frame and top-left corners.
    pub xp_blocks: (&'a [RgbaImage], Option<crate::xp_timer::XpBlocks>),
    pub image: &'a RgbaImage,
    pub foreground: Option<&'a RgbaImage>,
    pub communication: Option<&'a RgbaImage>,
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
/// (including the Earth branch 152..=155) start on magic (0).
fn default_skill_category(profession: Option<u8>) -> u8 {
    if matches!(profession, Some(100..=145 | 152..=155)) {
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
        Action::Communication(
            communication::Control::Background
                | communication::Control::Window
                | communication::Control::List
                | communication::Control::HelpWindow
                | communication::Control::Input
                | communication::Control::BlockName
        ) | Action::SelectSkill(_)
            | Action::Proficiency(_)
            | Action::StatusIcon(_)
            | Action::TradeSilverFocus
            | Action::TradeEmoneyFocus
            | Action::Revive
            | Action::ReviveHere
            | Action::RestoreAppearance(_)
    )
}

// Assets, saved state and layout
mod control_art;
mod controls;
mod formatting;
mod geometry;
mod hit_testing;
mod layout;
mod load;
mod panel_controls;
mod synchronization;

use formatting::*;
pub(crate) use geometry::footer_top;
pub use geometry::viewport_rect;
use geometry::*;

// Pointer and keyboard actions
mod button_actions;
mod crafting;
mod drag_drop;
mod input;
mod inspection;
mod services;
mod skills;

// HUD composition and overlays
mod badges;
mod confirmation;
mod draw_controls;
mod gauges;
mod item_slots;
mod panels;
mod render;
mod render_compose;
mod tooltips;
mod viewport_controls;

// Chat and social windows
mod booth_panel;
mod chat_rows;
mod chat_text;
pub(crate) mod communication;
mod community_actions;
mod composer;
mod friends_panel;
mod guild_panel;
mod item_lock;
#[cfg(feature = "dev-checks")]
mod market_checks;
mod market_dialog;
pub mod mentor;
mod mentor_rewards;
mod nobility;
mod partner_panel;
#[cfg(feature = "dev-checks")]
mod social_checks;
mod social_input;
#[cfg(unix)]
pub(crate) use social_input::EditTarget;
mod social_overlays;
mod social_panels;
mod team_panel;
pub(crate) mod text_edit;
mod trade_and_messages;
mod trade_panel;

// Headless exports and regression checks
#[cfg(feature = "dev-checks")]
mod exports;
#[cfg(feature = "dev-checks")]
mod hotbar_checks;
#[cfg(feature = "dev-checks")]
mod hud_exports;
#[cfg(feature = "dev-checks")]
mod shop_checks;
#[cfg(feature = "dev-checks")]
mod skill_checks;
#[cfg(feature = "dev-checks")]
mod unicode_checks;

#[cfg(test)]
mod social_tests;
#[cfg(test)]
#[path = "../tests/world_ui.rs"]
mod tests;
