//! `forbid_unsafe` passes a `lib.rs` that forbids `unsafe` and flags one that does not.

use orbinum_arch::rules::forbid_unsafe;
use orbinum_arch::source::RustFile;

#[test]
fn passes_a_forbidding_root() {
    let lib = RustFile::from_source("src/lib.rs", "//! a\n#![no_std]\n#![forbid(unsafe_code)]");
    assert!(forbid_unsafe(&lib).is_empty());
}

#[test]
fn flags_a_root_that_allows_it() {
    let lib = RustFile::from_source("src/lib.rs", "//! a\n#![no_std]");
    assert_eq!(forbid_unsafe(&lib).len(), 1);
}
