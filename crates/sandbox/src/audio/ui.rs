//! Interface, item and training-window cues, and which windows are open.
//! Native evidence: docs/actors-combat.md.

/// A non-positional client cue. The original plays these as the input is
/// handled, before any server reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ui {
    Open,
    Close,
    Click,
    /// The "start training and log out?" prompt (dialog 285).
    OfferOpen,
    /// Either training window closing (dialogs 284 and 285).
    WindowClose,
    AddPoint,
    ChangePage,
    /// A potion refused because its pool is already full.
    Error,
    Equip,
    Unequip,
    Sell,
    Repair,
}

impl Ui {
    pub const ALL: [Self; 12] = [
        Self::Open,
        Self::Close,
        Self::Click,
        Self::OfferOpen,
        Self::WindowClose,
        Self::AddPoint,
        Self::ChangePage,
        Self::Error,
        Self::Equip,
        Self::Unequip,
        Self::Sell,
        Self::Repair,
    ];

    pub const fn path(self) -> &'static str {
        match self {
            Self::Open => "sound/DlgOpen.wav",
            Self::Close => "sound/DlgClose.wav",
            Self::Click => "sound/BtnClick.wav",
            Self::OfferOpen => "sound/Open.wav",
            Self::WindowClose => "sound/window_close.wav",
            Self::AddPoint => "sound/AddPoint.wav",
            Self::ChangePage => "sound/ChangePage.wav",
            Self::Error => "sound/error.wav",
            Self::Equip => "sound/Equip.wav",
            Self::Unequip => "sound/Unequip.wav",
            Self::Sell => "sound/Sell.wav",
            Self::Repair => "sound/Fix.wav",
        }
    }
}

/// Which of the two training windows is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Training {
    Offer,
    Report,
}

#[derive(Clone, Copy, Default)]
pub struct Windows {
    pub panel: Option<crate::world_ui::Panel>,
    pub overlays: u32,
    pub training: Option<Training>,
}

impl Windows {
    pub fn with_training(mut self, training: Option<Training>) -> Self {
        self.training = training;
        self
    }

    /// The cues for moving from these windows to `next`, closes first.
    pub(super) fn cues(self, next: Self) -> impl Iterator<Item = Ui> {
        let switched = self.panel != next.panel;
        let closed = switched && self.panel.is_some() || self.overlays & !next.overlays != 0;
        let opened = switched && next.panel.is_some() || next.overlays & !self.overlays != 0;
        let training = self.training != next.training;
        [
            closed.then_some(Ui::Close),
            (training && self.training.is_some()).then_some(Ui::WindowClose),
            opened.then_some(Ui::Open),
            next.training.filter(|_| training).map(|shown| match shown {
                Training::Offer => Ui::OfferOpen,
                Training::Report => Ui::Open,
            }),
        ]
        .into_iter()
        .flatten()
    }
}
