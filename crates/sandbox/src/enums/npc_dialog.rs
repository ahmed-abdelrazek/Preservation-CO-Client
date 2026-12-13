#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Choice(u8),
    Input(u8),
    Close,
    Previous,
    Next,
}
