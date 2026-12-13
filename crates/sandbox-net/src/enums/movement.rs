use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Walk { running: bool, right_foot: bool },
    Jump,
}

pub enum Plan {
    Route {
        epoch: u64,
        from: [u16; 2],
        cells: Vec<[u16; 2]>,
        running: bool,
        durations: [Duration; 4],
    },
    Jump {
        epoch: u64,
        from: [u16; 2],
        to: [u16; 2],
        duration: Duration,
        facing: u16,
    },
    Stop {
        epoch: u64,
    },
    Face {
        epoch: u64,
        facing: u16,
    },
    Social {
        epoch: u64,
        action: crate::social::Social,
    },
}
