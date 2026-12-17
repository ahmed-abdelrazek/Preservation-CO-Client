use super::*;
impl Entities {
    pub(crate) fn visible_booth(&self, id: u32) -> bool {
        self.npcs.get(&id).is_some_and(|n| n.kind == 14)
    }
    pub(crate) fn booth_target(&self, flag: u32) -> Result<[u16; 2]> {
        let marker = self
            .npcs
            .values()
            .find(|n| n.kind == 16 && n.identity == flag)
            .ok_or("The shop flag is no longer nearby.")?;
        let x = marker.x.checked_add(2).ok_or("Invalid shop position.")?;
        let y = marker.y;
        let mat = x.checked_add(1).ok_or("Invalid booth position.")?;
        if self.npcs.values().any(|n| n.y == y && n.x == mat)
            || self.actors.values().any(|a| {
                a.spawn.human()
                    && a.position == [x, y]
                    && matches!(a.motion, crate::actors::Motion::Social(250))
            })
        {
            return Err("This shop space is already occupied.".into());
        }
        Ok([x, y])
    }
    pub(crate) fn mat_conflict(&self, owner: u32, hero: [u16; 2]) -> bool {
        self.npcs.values().any(|n| {
            n.kind == 14
                && n.identity != owner
                && n.x == hero[0].saturating_add(1)
                && n.y == hero[1]
        })
    }
}
