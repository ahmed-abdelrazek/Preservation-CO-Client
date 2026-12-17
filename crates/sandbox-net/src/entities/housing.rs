impl super::Entities {
    pub(crate) fn furniture_clear(&self, tile: [u16; 2]) -> bool {
        !self.npcs.values().any(|npc| [npc.x, npc.y] == tile)
    }
}
