#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Normal,
    Button,
    Text,
    Pickup,
    Npc,
    Repair,
    Attack,
    Invite,
    Trade,
    Friend,
    Inspect,
}
