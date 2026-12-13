use crate::packet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    ConnectingAccount,
    Authenticating,
    ConnectingGame,
    KeyExchange,
    WaitingForCharacter,
    CharacterReceived,
    WaitingForWorld,
    WorldReceived,
}

pub enum Event {
    Phase(Phase),
    Character(packet::UserInfo),
    World(packet::World),
    CreationRequired,
    CreationRejected(String),
    CreationAccepted,
    Failed(String),
}
