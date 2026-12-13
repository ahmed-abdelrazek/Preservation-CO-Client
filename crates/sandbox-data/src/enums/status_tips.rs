/// What the entry's numeric value means (the `Type=` key).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Remaining,
    Expiry,
    Count,
    Clickable,
}
