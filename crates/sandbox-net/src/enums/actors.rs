#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Idle,
    Walk(bool),
    Jump,
    Social(u32),
    Attack(u16),
    Dead,
    /// Native 0x4b7305: removing status 0x20 posts action 180 once, then standby.
    Revive,
    Pickup,
}
