#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Alpha,
    Additive,
    ColorAdditive,
    DestAdditive,
    AlphaDest,
    InvDestInvSrc,
    Npc(usize),
}
