use super::*;

impl Worker {
    pub(super) fn world_attributes(&self, map: u32, packet: &[u8]) -> Result<()> {
        let mut entities = self
            .entities
            .lock()
            .map_err(|_| "Entity state lock failed")?;
        let id = packet::dword(packet, 4)?;
        if map == 1038 && entities.gate_face(id).is_some() {
            if let Some((x, y, face)) = entities.gate_attributes(packet)? {
                drop(entities);
                self.dialog
                    .lock()
                    .map_err(|_| "Dialog lock failed")?
                    .gate_update(id, x, y, face);
            }
            return Ok(());
        }
        entities.attributes(packet)
    }
}
