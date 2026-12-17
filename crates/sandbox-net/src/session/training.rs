use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    Start(u32),
    Settle {
        trained: u16,
        remaining: u16,
        level: u16,
        fraction: u32,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainingEvent {
    Offer(Offer),
    Logout,
    Denied,
}
#[derive(Default)]
pub(crate) struct Training {
    event: Option<TrainingEvent>,
    offered: Option<Offer>,
    starting: bool,
}

fn request(action: u16) -> Vec<u8> {
    let mut b = vec![0; 12];
    b[..2].copy_from_slice(&12u16.to_le_bytes());
    b[2..4].copy_from_slice(&2044u16.to_le_bytes());
    b[4..6].copy_from_slice(&action.to_le_bytes());
    b
}
impl Training {
    fn receive(&mut self, b: &[u8]) -> Result<Option<Vec<u8>>> {
        let event = match packet::word(b, 2)? {
            2044 if matches!(b.len(), 12 | 16) => {
                packet::sized(b, 2044, b.len())?;
                match packet::word(b, 4)? {
                    0 if !self.starting => TrainingEvent::Offer(Offer::Start(packet::dword(b, 8)?)),
                    1 if self.starting => TrainingEvent::Logout,
                    2 => {
                        *self = Self::default();
                        return Ok(Some(request(3)));
                    }
                    5 => TrainingEvent::Denied,
                    _ => return Ok(None),
                }
            }
            2043 if matches!(b.len(), 16 | 20) => {
                packet::sized(b, 2043, b.len())?;
                TrainingEvent::Offer(Offer::Settle {
                    trained: packet::word(b, 4)?,
                    remaining: packet::word(b, 6)?,
                    level: packet::word(b, 8)?,
                    fraction: packet::dword(b, 12)?,
                })
            }
            _ => return Err("Invalid training response".into()),
        };
        self.event = Some(event);
        self.offered = if let TrainingEvent::Offer(o) = event {
            Some(o)
        } else {
            None
        };
        self.starting = false;
        Ok(None)
    }
    fn submit(
        &mut self,
        offer: Option<Offer>,
        enqueue: impl FnOnce(Vec<u8>) -> Result<()>,
    ) -> Result<()> {
        if self.starting {
            return Err("Waiting for the server to start training.".into());
        }
        let Some(o) = offer else {
            enqueue(request(0))?;
            *self = Self::default();
            return Ok(());
        };
        let bytes = self.confirm(o)?;
        if let Err(err) = enqueue(bytes) {
            self.starting = false;
            self.offered = Some(o);
            self.event = Some(TrainingEvent::Offer(o));
            return Err(err);
        }
        Ok(())
    }
    fn confirm(&mut self, offer: Offer) -> Result<Vec<u8>> {
        if self.offered != Some(offer) {
            return Err("Training information has changed".into());
        }
        self.offered = None;
        self.event = None;
        self.starting = matches!(offer, Offer::Start(_));
        Ok(request(if self.starting { 1 } else { 4 }))
    }
}
impl Worker {
    pub(super) fn training_preview(&self) -> Result<()> {
        self.state
            .lock()
            .map_err(|_| "Character lock failed")?
            .training = Training::default();
        self.send(request(3))
    }
    pub(super) fn training_response(&self, b: &[u8]) -> Result<()> {
        let next = self
            .state
            .lock()
            .map_err(|_| "Character lock failed")?
            .training
            .receive(b)?;
        if let Some(bytes) = next {
            self.send(bytes)?;
        }
        Ok(())
    }
}
impl Session {
    pub fn revisit_training(&self, offer: Offer) {
        if let Ok(mut s) = self.state.lock()
            && s.training.offered == Some(offer)
        {
            s.training.event = Some(TrainingEvent::Offer(offer));
        }
    }
    pub fn take_training_event(&self) -> Option<TrainingEvent> {
        self.state.lock().ok()?.training.event.take()
    }
    pub fn training_request(&self, offer: Option<Offer>) -> Result<()> {
        self.require_alive()?;
        let mut state = self.state.lock().map_err(|_| "Character lock failed")?;
        let s = state.snapshot().ok_or("Character not ready")?;
        if s.trade.open || s.booth.own_booth {
            return Err("Finish trading before training.".into());
        }
        if !matches!(offer, Some(Offer::Settle { .. })) && !s.has_heaven_blessing() {
            return Err("Offline training requires Heaven's Blessing.".into());
        }
        state
            .training
            .submit(offer, |bytes| self.transaction(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn start_requires_confirmation_and_acknowledgement() {
        let mut t = Training::default();
        t.receive(&request(1)).unwrap();
        assert_eq!(t.event, None);
        let b = [16, 0, 252, 7, 0, 0, 0, 0, 132, 3, 0, 0, 0, 0, 0, 0];
        assert!(t.receive(&b[..12]).is_err());
        t.receive(&b).unwrap();
        let o = Offer::Start(900);
        assert_eq!(t.event.take(), Some(TrainingEvent::Offer(o)));
        assert_eq!(
            t.confirm(o).unwrap(),
            [12, 0, 252, 7, 1, 0, 0, 0, 0, 0, 0, 0]
        );
        assert!(t.confirm(o).is_err());
        t.receive(&request(1)).unwrap();
        assert_eq!(t.event, Some(TrainingEvent::Logout));
    }
    #[test]
    fn failed_admission_keeps_confirmation_and_late_time_does_not_cancel_start() {
        let mut t = Training::default();
        t.receive(&request(0)).unwrap();
        let offer = Offer::Start(0);
        t.event.take();
        assert!(t.submit(Some(offer), |_| Err("queue full".into())).is_err());
        assert_eq!(t.event.take(), Some(TrainingEvent::Offer(offer)));
        t.submit(Some(offer), |_| Ok(())).unwrap();
        t.receive(&request(0)).unwrap();
        assert!(t.event.is_none());
        assert!(t.submit(None, |_| panic!("duplicate request")).is_err());
        t.receive(&request(1)).unwrap();
        assert_eq!(t.event, Some(TrainingEvent::Logout));
    }
    #[test]
    fn server_preview_with_allocation_tail() {
        let mut t = Training::default();
        let b = [
            20, 0, 251, 7, 0, 0, 132, 3, 100, 0, 0, 0, 86, 155, 112, 0, 0, 0, 0, 0,
        ];
        assert!(t.receive(&b[..16]).is_err());
        assert!(t.receive(&b).unwrap().is_none());
        assert_eq!(
            t.event,
            Some(TrainingEvent::Offer(Offer::Settle {
                trained: 0,
                remaining: 900,
                level: 100,
                fraction: 0x709b56
            }))
        );
    }
    #[test]
    fn preview_does_not_claim_rewards() {
        let mut t = Training::default();
        assert_eq!(t.receive(&request(2)).unwrap(), Some(request(3)));
        let b = [16, 0, 251, 7, 123, 0, 45, 0, 99, 0, 0, 0, 16, 39, 0, 0];
        for i in 0..16 {
            assert!(t.receive(&b[..i]).is_err());
        }
        assert!(t.receive(&b).unwrap().is_none());
        let o = Offer::Settle {
            trained: 123,
            remaining: 45,
            level: 99,
            fraction: 10000,
        };
        assert_eq!(t.event, Some(TrainingEvent::Offer(o)));
        assert!(t.confirm(Offer::Start(123)).is_err());
        assert_eq!(t.confirm(o).unwrap(), request(4));
        assert!(t.confirm(o).is_err());
    }
}
