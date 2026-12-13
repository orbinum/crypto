//! `err`: prefixes what failed to the underlying error's debug form.

use super::message::Error;

pub fn err(context: &str, e: impl core::fmt::Debug) -> Error {
    Error(format!("{context}: {e:?}"))
}
