use crate::{
    account_history, action, actors, assets, audio, character, cursors, display_scale, frontend,
    frontend_audio, frontend_view, map, minimap, motion_math, movement, native_icon, npc,
    npc_dialog, online_world, paperdoll, pickup, region_banner, renderer, simulation_clock,
    transfer_view, unicode_text, validation, warmup_check, world_audio, world_dialog,
    world_effects, world_handoff, world_info, world_ui,
};
use action::Action;
use assets::{Assets, Result};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};
const GAME_ICON: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/original.ico"));
fn app_icon(size: u16) -> Result<Option<winit::window::Icon>> {
    if GAME_ICON.is_empty() {
        return Ok(None);
    }
    let frame = cursors::cur(&native_icon::for_size(GAME_ICON, size)?)?;
    Ok(Some(winit::window::Icon::from_rgba(
        frame.rgba,
        u32::from(frame.width),
        u32::from(frame.height),
    )?))
}
struct FrameStats {
    since: Instant,
    count: u32,
    world_fps: Option<u32>,
}
impl FrameStats {
    fn new(now: Instant) -> Self {
        Self {
            since: now,
            count: 0,
            world_fps: None,
        }
    }
    fn reset(&mut self, now: Instant) {
        self.since = now;
        self.count = 0;
    }
}
struct AutoPathState {
    target: world_ui::AutoPathTarget,
    goal: [i32; 2],
    remaining: Vec<[u16; 2]>,
    chunk_end: [u16; 2],
    last_epoch: u64,
}
struct App {
    human_look: Option<online_world::HumanLook>,
    appearance_revision: Option<u64>,
    appearance_job:
        Option<std::thread::JoinHandle<std::result::Result<online_world::Appearance, String>>>,
    world_ui: world_ui::View,
    #[cfg(unix)]
    clipboard: crate::clipboard::Worker,
    warmup_check: Option<warmup_check::Check>,
    front: frontend::Frontend,
    front_view: frontend_view::View,
    world_dialog: world_dialog::View,
    npc_dialog: npc_dialog::View,
    /// Windows display scale; the client works in logical units (physical / scale).
    scale: f64,
    npc_pressed: Option<npc_dialog::Hit>,
    front_started: Instant,
    session: Option<sandbox_net::session::Session>,
    ui_pressed: Option<frontend::Action>,
    profile_path: PathBuf,
    cursors: Option<cursors::Cursors>,
    asset_root: PathBuf,
    character_job:
        Option<std::thread::JoinHandle<std::result::Result<character::Character, String>>>,
    world_job: Option<std::thread::JoinHandle<std::result::Result<online_world::Loaded, String>>>,
    world_ready: bool,
    world_transfer: bool,
    transfer_view: transfer_view::View,
    transfer_presented: bool,
    world_started: Option<Instant>,
    texture_floor: u64,
    world_handoff: Option<world_handoff::Handoff>,
    world_progress: Option<Arc<online_world::Progress>>,
    world_textures: Option<std::sync::mpsc::Receiver<online_world::Texture>>,
    npcs: npc::Scene,
    initial_spawn: [i32; 2],
    assets: Assets,
    map: map::Map,
    character: character::Character,
    portrait_character: Option<character::Character>,
    player: movement::Player,
    pre_ghost_running: Option<bool>,
    audio: Option<audio::MovementAudio>,
    fireworks: crate::fireworks::Fireworks,
    sky: crate::weather::Sky,
    frontend_audio: frontend_audio::FrontendAudio,
    world_audio: world_audio::WorldAudio,
    window: Option<Arc<Window>>,
    renderer: Option<renderer::Renderer>,
    cursor: [f32; 2],
    last: Instant,
    clock: simulation_clock::SimulationClock,
    previous_pose: movement::Pose,
    focused: bool,
    next_redraw: Instant,
    frame_stats: FrameStats,
    error: Option<String>,
    modifiers: winit::keyboard::ModifiersState,
    held: bool,
    queued_jump: Option<[i32; 2]>,
    spell_stun_until: Option<Instant>,
    online_goal: Option<([i32; 2], bool, bool)>,
    pending_pickup: Option<pickup::Intent<sandbox_net::ground::Target>>,
    pending_booth: Option<pickup::Intent<pickup::Booth>>,
    /// Target of the chase the session worker is running (UI mirror only).
    pending_attack: Option<u32>,
    preview_repeat: bool,
    last_npc_id: Option<u32>,
    movement_epoch: u64,
    auto_path: Option<AutoPathState>,
    autorun_started: Option<Instant>,
    autorun_end: Option<Instant>,
    region_tracker: region_banner::Tracker,
}
impl App {
    pub(super) fn clear_movement_intents(&mut self) {
        self.held = false;
        self.queued_jump = None;
        self.online_goal = None;
        self.pending_pickup = None;
    }
    pub(super) fn reset_map_runtime(&mut self, now: Instant) {
        self.clear_movement_intents();
        self.spell_stun_until = None;
        self.cancel_auto_path();
        self.autorun_end = None;
        self.clock.reset();
        self.last = now;
        self.previous_pose = self.player.pose();
        self.npcs = npc::Scene::default();
        self.npc_dialog
            .replace(&mut self.assets, sandbox_net::dialog::Snapshot::default());
        self.fireworks.clear();
        self.sky.clear();
        if let Some(audio) = &mut self.audio {
            audio.reset_combat();
        }
    }
}
mod commands;
mod events;
mod frontend_events;
mod housing;
mod interactions;
mod keyboard;
mod mouse;
mod navigation;
mod network;
mod pathfinding;
mod preview_combat;
mod redraw;
mod run;
mod service_commands;
mod team_follow;
mod window_update;
pub(crate) use run::run;
