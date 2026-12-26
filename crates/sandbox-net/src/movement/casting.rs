use super::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastRequirements {
    pub xp: bool,
    pub transformation: bool,
    pub mana: u32,
    pub stamina: u32,
}
impl CastRequirements {
    pub fn affordable(self, status: &crate::state::Snapshot) -> bool {
        [(2, self.mana), (9, self.stamina)]
            .into_iter()
            .all(|(key, cost)| {
                status
                    .attributes
                    .get(&key)
                    .is_none_or(|value| *value >= u64::from(cost))
            })
    }
}

#[derive(Default)]
pub(crate) struct Casting {
    pending: Option<(Duration, Context)>,
    until: Option<Instant>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Context {
    pub epoch: u64,
    pub form: u32,
    pub skill: u16,
    pub level: u16,
    pub xp: Option<Instant>,
    pub requirements: CastRequirements,
}
impl Casting {
    pub(crate) fn valid(&self, epoch: Option<u64>, status: &crate::state::Snapshot) -> bool {
        self.pending.is_some_and(|(_, c)| {
            Some(c.epoch) == epoch
                && c.form == crate::actors::transform_id(status.character.lookface)
                && (c.form == 0 || c.requirements.transformation && status.active_form().is_some())
                && (!c.requirements.xp || c.xp == status.xp_started && status.xp_ready())
                && c.requirements.affordable(status)
                && status
                    .skills
                    .iter()
                    .any(|s| (s.identity, s.level) == (c.skill, c.level))
                && crate::combat::validate_equipment(c.skill, &status.items).is_ok()
        })
    }
    pub(crate) fn ready(&self, now: Instant) -> bool {
        self.pending.is_none() && self.until.is_none_or(|t| t <= now)
    }
    pub(crate) fn queue(&mut self, delay: Duration, context: Context) {
        self.pending = Some((delay, context));
    }
    pub(crate) fn sent(&mut self, now: Instant) -> Option<Context> {
        let pending = self.pending.take();
        self.until = pending.and_then(|(delay, _)| now.checked_add(delay));
        pending.map(|(_, context)| context)
    }
    pub(crate) fn discard(&mut self) {
        self.pending = None;
    }
}

#[test]
fn queued_cast_rechecks_form_resources_epoch_and_xp_window() {
    let mut state = crate::state::State::default();
    state
        .initialize(crate::packet::UserInfo {
            identity: 42,
            name: "Fixture".into(),
            mate: String::new(),
            lookface: 1003,
            level: 130,
            profession: 15,
            hair: 0,
            health: 100,
            raw: vec![0; 75],
        })
        .unwrap();
    let start = Instant::now();
    let mut snapshot = state.snapshot().unwrap();
    snapshot.attributes.insert(26, 16);
    snapshot.attributes.insert(2, 5);
    snapshot.attributes.insert(9, 8);
    snapshot.xp_started = Some(start);
    let mut casting = Casting::default();
    snapshot.skills.push(crate::combat::Skill {
        identity: 1110,
        level: 0,
        experience: 0,
        raw: [0; 12],
    });
    casting.queue(
        std::time::Duration::ZERO,
        crate::movement::casting::Context {
            epoch: 1,
            form: 0,
            skill: 1110,
            level: 0,
            xp: Some(start),
            requirements: crate::movement::CastRequirements {
                xp: true,
                transformation: false,
                mana: 5,
                stamina: 8,
            },
        },
    );
    assert!(casting.valid(Some(1), &snapshot));
    assert!(!casting.valid(Some(2), &snapshot));
    snapshot.attributes.insert(2, 4);
    assert!(!casting.valid(Some(1), &snapshot));
    snapshot.attributes.insert(2, 5);
    snapshot.attributes.insert(9, 7);
    assert!(!casting.valid(Some(1), &snapshot));
    snapshot.attributes.insert(9, 8);
    assert!(casting.valid(Some(1), &snapshot));
    snapshot.character.lookface += 2_130_000_000;
    assert!(!casting.valid(Some(1), &snapshot));
    let (_, context) = casting.pending.as_mut().unwrap();
    context.form = 213;
    assert!(!casting.valid(Some(1), &snapshot));
    casting
        .pending
        .as_mut()
        .unwrap()
        .1
        .requirements
        .transformation = true;
    assert!(casting.valid(Some(1), &snapshot));
    snapshot.character.lookface = 1003;
    assert!(!casting.valid(Some(1), &snapshot));
    casting.pending.as_mut().unwrap().1.form = 0;
    snapshot.xp_started = None;
    assert!(!casting.valid(Some(1), &snapshot));
}

#[test]
fn recovery_is_measured_from_write_not_click() {
    let mut guard = Casting::default();
    let now = Instant::now();
    guard.queue(Duration::from_millis(500), Context::default());
    let sent = now + Duration::from_secs(2);
    assert!(!guard.ready(sent));
    guard.sent(sent);
    assert!(!guard.ready(sent + Duration::from_millis(499)));
    assert!(guard.ready(sent + Duration::from_millis(500)));
    guard.queue(Duration::from_secs(1), Context::default());
    guard.discard();
    assert!(guard.ready(sent + Duration::from_secs(1)));
}
