/// Knockback death flights (native 0x4d6b4e): the clip played while the corpse is
/// thrown, then its landed pose. `Short` is the cut-off flight (clips 370/371).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flight {
    Back,
    Left,
    Right,
    Forward,
    Short,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Action {
    #[default]
    Idle,
    CombatIdle,
    FlyIdle,
    FlyCombatIdle,
    FlyMove,
    FlyAttack,
    FlyHit,
    FlyDead,
    Takeoff,
    Land,
    WalkLeft,
    WalkRight,
    RunLeft,
    RunRight,
    Jump,
    Attack,
    AttackSecond,
    AttackFourth,
    Hurt,
    Dead,
    Corpse,
    Pickup,
    Hit,
    Magic,
    RapidFire,
    Spin,
    /// Native death falls by direction: 336/337 (direction 2, the attacker behind the victim) and
    /// 332/333, 334/335 (from either side); 330/331 is direction 1, the attacker in front.
    DeadFront,
    CorpseFront,
    DeadLeft,
    CorpseLeft,
    DeadRight,
    CorpseRight,
    /// Action 180, played when the dead status (0x20) is removed.
    Revive,
    FlightAir(Flight),
    FlightLanded(Flight),
    Social(sandbox_net::social::Social),
}
