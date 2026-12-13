//! `header` passes a file that opens with `//!` and flags one that does not, or that has
//! a blank line first.

use orbinum_arch::rules::header;
use orbinum_arch::source::RustFile;

#[test]
fn passes_a_file_with_a_header() {
    assert!(header(&RustFile::from_source("src/a.rs", "//! a\nfn a() {}")).is_empty());
}

#[test]
fn flags_a_file_without_one() {
    for text in ["fn a() {}", "\n//! late"] {
        let found = header(&RustFile::from_source("src/a.rs", text));
        assert_eq!(found.len(), 1, "{text:?}");
        assert_eq!(found[0].rule, "header");
    }
}
