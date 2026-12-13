use crate::combat::{Interaction, RoleEffect, SpellEffect};

#[derive(Clone, Debug)]
pub enum Event {
    /// Local action 280 begins after writing the request, without awaiting an echo.
    /// This cue changes presentation only, never inventory or floor ownership.
    PickupStarted {
        actor: u32,
        position: [u16; 2],
    },
    /// Native 1101/action 3 uses the picker identity, not the floor identity.
    Pickup {
        actor: u32,
        position: [u16; 2],
    },
    /// Presentation cue after a request was written; never a damage result.
    AttackStarted(Interaction),
    /// The local cast request was written. Native 0x4c48e8/0x4c4c9e play the skill's
    /// intone effect (record+468) on the hero at this moment, before any server reply.
    CastStarted {
        actor: u32,
        skill: u16,
        level: u16,
    },
    Interaction(Interaction),
    Spell(SpellEffect),
    RoleEffect(RoleEffect),
}
