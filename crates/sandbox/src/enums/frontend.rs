use crate::frontend::Created;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    Creation,
    World,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Login,
    Loading(Destination, Duration),
    Class,
    Details,
    Confirm,
    World,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Account,
    Password,
    Name,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Group(usize),
    Server(usize),
    GroupPage(bool),
    ServerPage(bool),
    Focus(Field),
    Login,
    Exit,
    Card(usize),
    Large(bool),
    Next,
    Back,
    Create,
    Accept,
    Cancel,
    ToggleHistory,
    ChooseAccount(usize),
    Remember,
    ClearAccount,
    Link(Link),
    Dismiss,
    DialogAccept,
    DialogCancel,
    OfflineTraining,
    Logout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    SignUp,
    Purchase,
    Help,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Confirmation {
    Remember(String),
    Clear(String),
    Exit,
}

pub enum Event {
    None,
    Exit,
    Prepare(Created),
    CreateOnline(Created),
    SaveHistory,
    Connect(sandbox_net::session::Login),
    Disconnect,
}
