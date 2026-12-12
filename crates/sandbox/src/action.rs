// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Action {
    #[default]
    Idle,
    WalkLeft,
    WalkRight,
    RunLeft,
    RunRight,
    Jump,
    Attack,
    Hurt,
    Dead,
    Corpse,
    Pickup,
    Hit,
    Magic,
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

impl Action {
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
    pub const ALL: [Self; 41] = [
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
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::Idle => 0,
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
            Self::WalkLeft => 110,
            Self::WalkRight => 111,
            Self::RunLeft => 120,
            Self::RunRight => 121,
            Self::Jump => 130,
            Self::Social(action) => action.id(),
            Self::Attack => 401,
            Self::Hurt => 310,
            Self::Dead => 330,
            Self::Corpse => 331,
            Self::Pickup => 280,
            Self::Hit => 320,
            Self::Magic => 903,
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
            Self::DeadFront | Self::DeadLeft | Self::DeadRight | Self::FlightAir(_) => {
                Some(Self::Dead)
            }
            Self::CorpseFront | Self::CorpseLeft | Self::CorpseRight | Self::FlightLanded(_) => {
                Some(Self::Corpse)
            }
            Self::Revive => Some(Self::Idle),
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
            Self::WalkLeft | Self::WalkRight | Self::RunLeft | Self::RunRight | Self::Jump
        )
    }

    /// Native attack actions 401..404 (swing combo); see `reaction_allowed`.
    pub const fn is_attacking(self) -> bool {
        matches!(self, Self::Attack | Self::Spin)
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
        Action::Pickup | Action::Attack | Action::Spin | Action::Magic => !current.is_locomotion(),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::Action;

    #[test]
    fn cool_lie_and_sit_hold_without_wrapping() {
        use sandbox_net::social::Social;
        let cool = Action::Social(Social::Cool);
        let lie = Action::Social(Social::Lie);
        assert_eq!(cool.presentation(0.5, 1.0), (cool, Some(0.5)));
        assert_eq!(cool.presentation(1.0, 1.0), (cool, Some(1.0)));
        assert_eq!(cool.presentation(5.0, 1.0), (cool, Some(1.0)));
        assert_eq!(lie.presentation(5.0, 1.0), (lie, Some(1.0)));
        let sit = Action::Social(Social::Sit);
        assert_eq!(sit.presentation(5.0, 1.0), (sit, Some(1.0)));
        let dance = Action::Social(Social::Dance);
        assert_eq!(dance.presentation(5.5, 1.0), (dance, Some(0.5)));
    }

    #[test]
    fn hits_do_not_replace_moving_swinging_or_hit_poses() {
        use super::reaction_allowed as allowed;
        for moving in [
            Action::WalkLeft,
            Action::WalkRight,
            Action::RunLeft,
            Action::RunRight,
            Action::Jump,
        ] {
            assert!(!allowed(moving, Action::Hit), "{moving:?}");
            assert!(!allowed(moving, Action::Hurt), "{moving:?}");
            assert!(!allowed(moving, Action::Pickup), "{moving:?}");
            assert!(!allowed(moving, Action::Attack), "{moving:?}");
        }
        assert!(!allowed(Action::Attack, Action::Hit));
        assert!(!allowed(Action::Spin, Action::Hurt));
        assert!(!allowed(Action::Hit, Action::Hurt));
        // Standing still, a hit or a swing is shown.
        assert!(allowed(Action::Idle, Action::Hit));
        assert!(allowed(Action::Idle, Action::Hurt));
        assert!(allowed(Action::Idle, Action::Attack));
        assert!(allowed(Action::Idle, Action::Pickup));
        // The native predicate list has no entry for a miss (310), so one may
        // follow a swing's recovery but not interrupt a swing.
        assert!(allowed(Action::Hurt, Action::Hit));
    }

    #[test]
    fn actions_keep_their_catalog_and_storage_order() {
        assert_eq!(Action::ALL.map(Action::index), std::array::from_fn(|i| i));
        assert_eq!(
            Action::ALL.map(Action::catalog_id),
            [
                100, 110, 111, 120, 121, 130, 230, 210, 170, 150, 160, 270, 1, 190, 200, 250, 401,
                310, 330, 331, 280, 320, 903, 403, 336, 337, 332, 333, 334, 335, 180, 340, 341,
                342, 343, 344, 345, 346, 347, 370, 371
            ]
        );
    }
}
