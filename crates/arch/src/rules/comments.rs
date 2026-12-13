//! `comments`: after the header, no line is a comment (`///`, `//`, `//!`) and no code
//! carries one at its end or opens a block comment. Literals are blanked first
//! (`code_only`), so `"https://…"` is not a comment.

use super::Violation;
use crate::source::{code_only, RustFile};

pub fn comments(file: &RustFile) -> Vec<Violation> {
    file.body()
        .filter_map(|(number, line)| {
            let code = code_only(line);
            let trimmed = code.trim_start();
            if trimmed.starts_with("//") {
                Some("a comment outside the header: say it in the header")
            } else if code.contains("//") {
                Some("a comment at the end of a line: say it in the header")
            } else if code.contains("/*") {
                Some("a block comment: say it in the header")
            } else {
                None
            }
            .map(|message| Violation::new(&file.rel, number, "comments", message))
        })
        .collect()
}
