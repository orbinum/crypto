//! `comments` flags a doc comment, a line comment, a late `//!`, a comment at the end of
//! a line and a block comment, each at its line, and passes slashes inside literals.

use crate::support::SL;
use orbinum_arch::rules::comments;
use orbinum_arch::source::RustFile;

fn lines_flagged(body: &str) -> Vec<usize> {
    comments(&RustFile::from_source(
        "src/a.rs",
        &format!("{SL}! h\n{body}"),
    ))
    .iter()
    .map(|violation| violation.line)
    .collect()
}

#[test]
fn flags_every_kind_of_comment() {
    let body = [
        format!("{SL}/ doc"),
        format!("    {SL} note"),
        format!("{SL}! late"),
        format!("let a = 1; {SL} end"),
        "let b = /* x */ 2;".to_string(),
        "fn ok() {}".to_string(),
    ]
    .join("\n");
    assert_eq!(lines_flagged(&body), [2, 3, 4, 5, 6]);
}

#[test]
fn passes_slashes_inside_literals() {
    let body = [
        "let url = \"https://orbinum.io\";",
        "let glob = \"a/*b\";",
        "use a::*;",
    ]
    .join("\n");
    assert!(lines_flagged(&body).is_empty());
}
