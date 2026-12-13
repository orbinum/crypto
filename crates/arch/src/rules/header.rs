//! `header`: a file opens with its `//!` header, on its first line.

use super::Violation;
use crate::source::RustFile;

pub fn header(file: &RustFile) -> Vec<Violation> {
    if file.header_len() > 0 {
        return Vec::new();
    }
    vec![Violation::new(
        &file.rel,
        1,
        "header",
        "the file does not open with a `//!` header",
    )]
}
