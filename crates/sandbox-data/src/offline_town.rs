//! Local presentation data only. Keep SQL, player data and NPC tasks out of the UI cache.
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Town {
    pub map: u32,
    pub npcs: Vec<Resident>,
    pub guards: Vec<Post>,
}

#[derive(Serialize, Deserialize)]
pub struct Resident {
    pub id: u32,
    pub name: String,
    pub position: [u16; 2],
    pub look: u16,
    pub kind: u16,
    pub sort: u16,
}

#[derive(Serialize, Deserialize)]
pub struct Post {
    pub id: u32,
    pub origin: [u16; 2],
    pub size: [u16; 2],
    pub count: u16,
    pub look: u32,
    pub name: String,
    pub level: u16,
    pub health: u16,
}
