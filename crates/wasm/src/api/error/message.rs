//! `Error`: an error crossing to JS as its message. The file is `message` because an
//! `error` inside `error` is clippy's `module_inception`.

#[derive(Debug, PartialEq, Eq)]
pub struct Error(pub String);
