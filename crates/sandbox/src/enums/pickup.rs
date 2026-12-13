#[derive(Debug, PartialEq, Eq)]
pub enum State {
    Waiting,
    Ready,
    Cancelled,
}
