//! `forbid_unsafe`: a crate's `lib.rs` carries `#![forbid(unsafe_code)]`.

use super::Violation;
use crate::source::RustFile;

pub fn forbid_unsafe(lib: &RustFile) -> Vec<Violation> {
    if lib
        .lines
        .iter()
        .any(|line| line.trim() == "#![forbid(unsafe_code)]")
    {
        return Vec::new();
    }
    vec![Violation::new(
        &lib.rel,
        0,
        "forbid_unsafe",
        "`lib.rs` does not forbid `unsafe` (`#![forbid(unsafe_code)]`)",
    )]
}
