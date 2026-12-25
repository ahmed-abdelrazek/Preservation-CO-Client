// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
pub mod action_delay;
pub mod action_effect;
pub mod audio;
pub mod c3;
mod content;
pub mod dat;
pub mod drop_sound;
pub mod enums;
pub mod experience;
pub mod ini;
pub mod magic;
pub mod map;
pub mod map_destination;
pub mod offline_town;
mod reader;
pub mod region;
pub mod servers;
pub mod status_effect;
pub mod status_tips;
pub mod terrain_magic;
mod tq_archive_hash;
pub mod wdf;
pub mod weapon_action;
pub mod weapon_effect;
pub mod weather_sound;
pub use content::{ContentError, ContentSource, VirtualPath};
pub use reader::SliceReader;

#[cfg(test)]
fn supplied_ini_file(name: &str) -> Option<Vec<u8>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.try_exists().expect("inspect 5065 installation") {
        return None;
    }
    let path = root.join("ini").join(name);
    Some(std::fs::read(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display())))
}
