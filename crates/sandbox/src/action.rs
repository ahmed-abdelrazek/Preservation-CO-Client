// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
pub use crate::enums::action::{Action, Flight};
impl Flight {
    const fn slot(self) -> usize {
        match self {
            Self::Back => 0,
            Self::Left => 1,
            Self::Right => 2,
            Self::Forward => 3,
            Self::Short => 4,
        }
    }
    /// Native flight clip: 340, 342, 344, 346 or 370; the landed clip is one higher.
    pub const fn clip(self) -> u32 {
        match self {
            Self::Back => 340,
            Self::Left => 342,
            Self::Right => 344,
            Self::Forward => 346,
            Self::Short => 370,
        }
    }
}

impl Action {
    pub const fn swing(swing: sandbox_net::combat::Swing) -> Self {
        use sandbox_net::combat::Swing;
        match swing {
            Swing::First => Self::Attack,
            Swing::Second => Self::AttackSecond,
            Swing::Third => Self::Spin,
            Swing::Fourth => Self::AttackFourth,
        }
    }
    /// Cool, Lie and Sit finish their transition and retain the final pose.
    pub fn presentation(self, elapsed: f32, duration: f32) -> (Self, Option<f32>) {
        let progress = elapsed.max(0.0) / duration.max(0.001);
        match self {
            Self::Social(
                sandbox_net::social::Social::Cool
                | sandbox_net::social::Social::Lie
                | sandbox_net::social::Social::Sit,
            ) => (self, Some(progress.min(1.0))),
            _ => (self, Some(progress.fract())),
        }
    }
    pub const ALL: [Self; 53] = [
        Self::Idle,
        Self::WalkLeft,
        Self::WalkRight,
        Self::RunLeft,
        Self::RunRight,
        Self::Jump,
        Self::Social(sandbox_net::social::Social::Cool),
        Self::Social(sandbox_net::social::Social::Kneel),
        Self::Social(sandbox_net::social::Social::Sad),
        Self::Social(sandbox_net::social::Social::Happy),
        Self::Social(sandbox_net::social::Social::Angry),
        Self::Social(sandbox_net::social::Social::Lie),
        Self::Social(sandbox_net::social::Social::Dance),
        Self::Social(sandbox_net::social::Social::Wave),
        Self::Social(sandbox_net::social::Social::Bow),
        Self::Social(sandbox_net::social::Social::Sit),
        Self::Attack,
        Self::Hurt,
        Self::Dead,
        Self::Corpse,
        Self::Pickup,
        Self::Hit,
        Self::Magic,
        Self::Spin,
        Self::DeadFront,
        Self::CorpseFront,
        Self::DeadLeft,
        Self::CorpseLeft,
        Self::DeadRight,
        Self::CorpseRight,
        Self::Revive,
        Self::FlightAir(Flight::Back),
        Self::FlightLanded(Flight::Back),
        Self::FlightAir(Flight::Left),
        Self::FlightLanded(Flight::Left),
        Self::FlightAir(Flight::Right),
        Self::FlightLanded(Flight::Right),
        Self::FlightAir(Flight::Forward),
        Self::FlightLanded(Flight::Forward),
        Self::FlightAir(Flight::Short),
        Self::FlightLanded(Flight::Short),
        Self::RapidFire,
        Self::CombatIdle,
        Self::AttackSecond,
        Self::AttackFourth,
        Self::FlyIdle,
        Self::FlyCombatIdle,
        Self::FlyMove,
        Self::FlyAttack,
        Self::FlyHit,
        Self::FlyDead,
        Self::Takeoff,
        Self::Land,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::Idle => 0,
            Self::CombatIdle => 42,
            Self::AttackSecond => 43,
            Self::AttackFourth => 44,
            Self::FlyIdle => 45,
            Self::FlyCombatIdle => 46,
            Self::FlyMove => 47,
            Self::FlyAttack => 48,
            Self::FlyHit => 49,
            Self::FlyDead => 50,
            Self::Takeoff => 51,
            Self::Land => 52,
            Self::WalkLeft => 1,
            Self::WalkRight => 2,
            Self::RunLeft => 3,
            Self::RunRight => 4,
            Self::Jump => 5,
            Self::Social(action) => 6 + action.index(),
            Self::Attack => 16,
            Self::Hurt => 17,
            Self::Dead => 18,
            Self::Corpse => 19,
            Self::Pickup => 20,
            Self::Hit => 21,
            Self::Magic => 22,
            Self::RapidFire => 41,
            Self::Spin => 23,
            Self::DeadFront => 24,
            Self::CorpseFront => 25,
            Self::DeadLeft => 26,
            Self::CorpseLeft => 27,
            Self::DeadRight => 28,
            Self::CorpseRight => 29,
            Self::Revive => 30,
            Self::FlightAir(flight) => 31 + flight.slot() * 2,
            Self::FlightLanded(flight) => 32 + flight.slot() * 2,
        }
    }

    pub const fn catalog_id(self) -> u32 {
        match self {
            Self::Idle => 100,
            Self::CombatIdle => 300,
            Self::FlyIdle => 501,
            Self::FlyCombatIdle => 502,
            Self::FlyMove => 510,
            Self::FlyAttack => 520,
            Self::FlyHit => 560,
            Self::FlyDead => 550,
            Self::Takeoff => 540,
            Self::Land => 530,
            Self::WalkLeft => 110,
            Self::WalkRight => 111,
            Self::RunLeft => 120,
            Self::RunRight => 121,
            Self::Jump => 130,
            Self::Social(action) => action.id(),
            Self::Attack => 401,
            Self::AttackSecond => 402,
            Self::AttackFourth => 404,
            Self::Hurt => 310,
            Self::Dead => 330,
            Self::Corpse => 331,
            Self::Pickup => 280,
            Self::Hit => 320,
            Self::Magic => 903,
            Self::RapidFire => 620,
            Self::Spin => 403,
            Self::DeadFront => 336,
            Self::CorpseFront => 337,
            Self::DeadLeft => 332,
            Self::CorpseLeft => 333,
            Self::DeadRight => 334,
            Self::CorpseRight => 335,
            Self::Revive => 180,
            Self::FlightAir(flight) => flight.clip(),
            Self::FlightLanded(flight) => flight.clip() + 1,
        }
    }

    /// The authored clip to use when a body has no motion for this action, so
    /// an optional variant never prevents a model from loading.
    pub const fn fallback(self) -> Option<Self> {
        match self {
            Self::DeadFront
            | Self::DeadLeft
            | Self::DeadRight
            | Self::FlightAir(_)
            | Self::FlyDead => Some(Self::Dead),
            Self::CorpseFront | Self::CorpseLeft | Self::CorpseRight | Self::FlightLanded(_) => {
                Some(Self::Corpse)
            }
            Self::RapidFire | Self::AttackSecond | Self::AttackFourth => Some(Self::Attack),
            Self::FlyAttack => Some(Self::Attack),
            Self::FlyHit => Some(Self::Hit),
            Self::CombatIdle | Self::FlyIdle | Self::FlyCombatIdle | Self::FlyMove => {
                Some(Self::Idle)
            }
            Self::Revive | Self::Takeoff | Self::Land => Some(Self::Idle),
            _ => None,
        }
    }

    pub const fn paired_action(self) -> Option<Self> {
        match self {
            Self::WalkRight => Some(Self::WalkLeft),
            Self::RunRight => Some(Self::RunLeft),
            _ => None,
        }
    }

    /// Walking, running or jumping: the position follows network steps.
    pub const fn is_locomotion(self) -> bool {
        matches!(
            self,
            Self::WalkLeft
                | Self::WalkRight
                | Self::RunLeft
                | Self::RunRight
                | Self::Jump
                | Self::FlyMove
        )
    }

    /// Native attack actions 401..404 (swing combo); see `reaction_allowed`.
    pub const fn is_attacking(self) -> bool {
        matches!(
            self,
            Self::Attack
                | Self::AttackSecond
                | Self::Spin
                | Self::AttackFourth
                | Self::RapidFire
                | Self::FlyAttack
        )
    }
}

/// Whether `reaction` may replace the local player's current pose `current`.
///
/// Native receiver 0x4be685 (frozen Conquer.exe, REA 7.1.0) posts the hero's hit
/// command (action 320, or 310 for a miss) only when both 0x4b4ad5 and 0x4b4b91
/// are false: 0x4b4ad5 is true for the hero's walk/run/jump family
/// (110, 115, 120, 121, 125, 126, 130..132) and for 140, 320, 470 and 510, and
/// 0x4b4b91 -> 0x4b4b5f is true for attack actions 401..404, 470, 520 and 620.
/// A hit therefore neither interrupts a step or jump nor replaces a swing; it is
/// simply not shown. Our own presentation overrides (pickup, swing, cast) follow
/// the same principle: they never replace a moving pose, so a pose without foot
/// motion cannot slide along the network steps.
pub fn reaction_allowed(current: Action, reaction: Action) -> bool {
    match reaction {
        Action::Hit | Action::Hurt => {
            !(current.is_locomotion() || current == Action::Hit || current.is_attacking())
        }
        Action::Pickup | Action::Magic => !current.is_locomotion(),
        action if action.is_attacking() => !current.is_locomotion(),
        _ => true,
    }
}

#[cfg(test)]
#[path = "tests/action.rs"]
mod tests;
