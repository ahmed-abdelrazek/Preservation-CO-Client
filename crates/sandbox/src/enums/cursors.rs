#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Normal,
    Button,
    Text,
    Pickup,
    Npc,
    Repair,
}
