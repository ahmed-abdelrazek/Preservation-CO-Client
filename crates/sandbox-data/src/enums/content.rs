use crate::VirtualPath;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContentError {
    InvalidPath(String),
    NotFound(VirtualPath),
    Truncated {
        context: &'static str,
        offset: usize,
        needed: usize,
        available: usize,
    },
    InvalidData {
        context: &'static str,
        detail: String,
    },
}
