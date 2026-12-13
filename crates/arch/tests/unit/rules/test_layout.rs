//! `test_layout` passes the two binaries with files under their folders and `support`,
//! and flags a missing binary and a loose test file.

use orbinum_arch::rules::test_layout;
use orbinum_arch::source::RustFile;

fn files(rels: &[&str]) -> Vec<RustFile> {
    rels.iter()
        .map(|rel| RustFile::from_source(rel, "//! a"))
        .collect()
}

#[test]
fn passes_the_two_binaries() {
    let tests = files(&[
        "tests/unit/main.rs",
        "tests/unit/a/b.rs",
        "tests/e2e/main.rs",
        "tests/e2e/flow.rs",
        "tests/support/mod.rs",
    ]);
    assert!(test_layout(&tests).is_empty());
}

#[test]
fn flags_a_missing_binary_and_a_loose_file() {
    let found = test_layout(&files(&["tests/unit/main.rs", "tests/loose.rs"]));
    let files: Vec<&str> = found
        .iter()
        .map(|violation| violation.file.as_str())
        .collect();
    assert_eq!(files, ["tests/e2e/main.rs", "tests/loose.rs"]);
}
