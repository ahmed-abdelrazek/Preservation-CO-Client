#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
mod account_history;
mod action;
mod actors;
mod app;
mod assets;
mod audio;
mod character;
mod clipboard;
mod currency;
mod cursors;
mod display_scale;
mod enums;
mod fireworks;
mod frontend;
mod frontend_audio;
mod frontend_layout;
mod frontend_view;
mod hotbar;
mod inventory_slots;
mod item_catalog;
mod labels;
mod login_intro;
mod map;
mod minimap;
mod motion_math;
mod movement;
#[path = "../native_icon.rs"]
mod native_icon;
mod npc;
mod npc_dialog;
mod online_world;
mod paperdoll;
mod pickup;
mod projectile;
mod purchase;
mod region_banner;
mod renderer;
mod scene_zoom;
mod simulation_clock;
mod status_panel;
mod texture_stream;
mod transfer_view;
mod unicode_text;
mod validation;
mod vitals;
mod warmup_check;
mod weapon_effects;
mod weather;
mod world_audio;
mod world_dialog;
mod world_effects;
mod world_handoff;
mod world_info;
mod world_ui;
mod xp_timer;
/// The Windows build has no console, so a panic would otherwise leave nothing
/// behind but an exit code. Record it, with a backtrace, in the temp directory
/// before the default handler runs.
fn install_panic_log() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs());
        let text = format!(
            "[unix {seconds}] thread '{}' panicked: {info}\n{}\n\n",
            thread.name().unwrap_or("<unnamed>"),
            std::backtrace::Backtrace::force_capture()
        );
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::temp_dir().join("conquer-sandbox-panic.log"))
        {
            let _ = std::io::Write::write_all(&mut file, text.as_bytes());
        }
        previous(info);
    }));
}

fn main() {
    install_panic_log();
    if let Err(error) = app::run() {
        eprintln!("Sandbox: {error}");
        std::process::exit(1);
    }
}
