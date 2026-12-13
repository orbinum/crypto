//! `RustFile`: the header is the leading `//!` block; barrels are `lib.rs`, `main.rs` and
//! `mod.rs`; the body is numbered from the file's first line; `load` makes the path
//! crate-relative with `/`.

use crate::support::temp_tree;
use orbinum_arch::source::RustFile;

#[test]
fn the_header_is_the_leading_block() {
    let file = RustFile::from_source("src/a.rs", "//! one\n//! two\n\nfn a() {}\n//! late");
    assert_eq!(file.header_len(), 2);
    assert_eq!(
        RustFile::from_source("src/a.rs", "fn a() {}").header_len(),
        0
    );
}

#[test]
fn knows_a_barrel_by_its_name() {
    for rel in ["src/lib.rs", "tests/unit/main.rs", "src/note/mod.rs"] {
        assert!(RustFile::from_source(rel, "").is_barrel(), "{rel}");
    }
    assert!(!RustFile::from_source("src/note/owner.rs", "").is_barrel());
}

#[test]
fn numbers_the_body_from_the_first_line() {
    let file = RustFile::from_source("src/a.rs", "//! h\nuse x;\nfn a() {}");
    let body: Vec<(usize, &str)> = file.body().collect();
    assert_eq!(body, [(2, "use x;"), (3, "fn a() {}")]);
}

#[test]
fn loads_with_a_crate_relative_path() {
    let root = temp_tree("rust-file", &[("src/note/owner.rs", "//! h\nfn a() {}\n")]);
    let file = RustFile::load(&root, &root.join("src").join("note").join("owner.rs")).unwrap();
    assert_eq!(file.rel, "src/note/owner.rs");
    assert_eq!(file.lines, ["//! h", "fn a() {}"]);
}
