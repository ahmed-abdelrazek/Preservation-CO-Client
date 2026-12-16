use super::*;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Refresh {
    next: Option<Instant>,
    queried: BTreeMap<u32, (u32, Instant)>,
}
impl Refresh {
    pub(super) fn forget(&mut self, id: u32) {
        self.queried.remove(&id);
    }
}

impl Entities {
    // 1010/115 targets a player, not a mat. Only query visible vendors.
    pub(crate) fn due_hawk(&mut self, now: Instant) -> Option<u32> {
        if self.hawks.next.is_some_and(|t| now < t) {
            return None;
        }
        self.hawks.next = Some(now + Duration::from_millis(250));
        self.hawks
            .queried
            .retain(|id, _| self.npcs.contains_key(id));
        let mats: BTreeMap<_, _> = self
            .npcs
            .values()
            .filter(|n| n.kind == 14)
            .map(|n| ([n.x, n.y], n.identity))
            .collect();
        if mats.is_empty() {
            return None;
        }
        let (_, mat, id) = self
            .actors
            .values()
            .filter_map(|actor| {
                let id = actor.spawn.identity;
                if id == self.local_identity || !actor.spawn.human() {
                    return None;
                }
                let [x, y] = actor.position;
                let mat = *mats.get(&[x.checked_add(1)?, y])?;
                let last = self
                    .hawks
                    .queried
                    .get(&mat)
                    .filter(|(owner, _)| *owner == id)
                    .map(|(_, at)| *at);
                let interval = Duration::from_secs(if actor.hawk.is_empty() { 3 } else { 10 });
                if last.is_some_and(|t| now.saturating_duration_since(t) < interval) {
                    return None;
                }
                Some((last, mat, id))
            })
            .min()?;
        self.hawks.queried.insert(mat, (id, now));
        Some(id)
    }
}
