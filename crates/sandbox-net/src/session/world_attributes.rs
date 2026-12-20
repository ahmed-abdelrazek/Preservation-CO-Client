use super::*;

impl Worker {
    pub(super) fn world_attributes(&self, map: u32, packet: &[u8]) -> Result<()> {
        let mut entities = super::lock(&self.entities, "Entity state")?;
        let id = packet::dword(packet, 4)?;
        if entities.structure_on_map(map, id) {
            if let Some((x, y, face)) = entities.structure_attributes(packet)? {
                drop(entities);
                super::lock(&self.dialog, "Dialog")?.gate_update(id, x, y, face);
            }
            return Ok(());
        }
        entities.attributes(packet)
    }
}
