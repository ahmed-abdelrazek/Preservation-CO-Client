use super::{Duration, Instant};

#[derive(Default)]
pub(crate) struct Casting {
    pending: Option<Duration>,
    until: Option<Instant>,
}

impl Casting {
    pub(crate) fn ready(&self, now: Instant) -> bool {
        self.pending.is_none() && self.until.is_none_or(|t| t <= now)
    }
    pub(crate) fn queue(&mut self, delay: Duration) {
        self.pending = Some(delay);
    }
    pub(crate) fn sent(&mut self, now: Instant) {
        self.until = self.pending.take().and_then(|delay| now.checked_add(delay));
    }
    pub(crate) fn discard(&mut self) {
        self.pending = None;
    }
}

#[test]
fn recovery_is_measured_from_write_not_click() {
    let mut guard = Casting::default();
    let now = Instant::now();
    guard.queue(Duration::from_millis(500));
    let sent = now + Duration::from_secs(2);
    assert!(!guard.ready(sent));
    guard.sent(sent);
    assert!(!guard.ready(sent + Duration::from_millis(499)));
    assert!(guard.ready(sent + Duration::from_millis(500)));
    guard.queue(Duration::from_secs(1));
    guard.discard();
    assert!(guard.ready(sent + Duration::from_secs(1)));
}
