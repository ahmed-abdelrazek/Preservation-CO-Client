#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// The intent can no longer be satisfied: drop it and cancel attacks.
    Cancel,
    Wait,
    /// Adjacent but still stepping: halt future steps and wait.
    Stop,
    /// Adjacent and idle: stop, face the target and attack.
    Engage {
        facing: Option<u16>,
    },
    /// Engaged but the target moved away: cancel the attack and re-approach.
    Disengage,
    /// Walk toward `goal` (a free tile next to the target) along `cells`.
    Approach {
        goal: [i32; 2],
        cells: Vec<[u16; 2]>,
    },
}
