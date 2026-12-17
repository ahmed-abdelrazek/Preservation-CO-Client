use super::{Movement, Plan};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Life {
    #[default]
    Alive,
    Fallen,
    Ghost,
}

impl Life {
    pub(crate) fn received(lookface: u32, flags: u64) -> Self {
        if crate::actors::is_ghost(lookface, flags) {
            Self::Ghost
        } else if flags & 0x20 != 0 {
            Self::Fallen
        } else {
            Self::Alive
        }
    }
    pub(super) fn permits(self, plan: &mut Plan) -> bool {
        match (self, plan) {
            (Self::Alive, _) | (_, Plan::Stop { .. }) => true,
            (Self::Ghost, Plan::Route { running, .. }) => {
                *running = false;
                true
            }
            _ => false,
        }
    }
}

impl Movement {
    pub(crate) fn update_life(&mut self, life: Life) {
        if self.life == life {
            return;
        }
        self.life = life;
        self.invalidate_input();
    }
    pub(crate) fn invalidate_input(&mut self) {
        // Invalidate coalesced input but finish the already committed step.
        self.stun_stop();
        if let Some(s) = &mut self.snapshot {
            s.epoch = s.epoch.wrapping_add(1);
        }
    }
}
