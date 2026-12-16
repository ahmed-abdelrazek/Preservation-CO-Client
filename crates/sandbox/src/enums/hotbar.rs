use sandbox_net::social::Social;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    Social(Social),
    Consumable(u32),
    Skill(u16),
}
