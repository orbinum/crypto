//! `barrels` passes declarations, re-exports and attributes in `lib.rs`, `main.rs` and
//! `mod.rs`, flags every kind of item in them, and leaves other files alone.

use orbinum_arch::rules::barrels;
use orbinum_arch::source::RustFile;

#[test]
fn passes_declarations_and_reexports() {
    let text = [
        "//! map",
        "#![no_std]",
        "extern crate alloc;",
        "pub mod a;",
        "mod b;",
        "#[cfg(feature = \"x\")]",
        "pub mod c;",
        "pub use a::{one, Two};",
        "pub(crate) use b::three;",
    ]
    .join("\n");
    for rel in ["src/lib.rs", "src/x/mod.rs", "tests/unit/main.rs"] {
        assert!(
            barrels(&RustFile::from_source(rel, &text)).is_empty(),
            "{rel}"
        );
    }
}

#[test]
fn flags_every_item() {
    let items = [
        "fn a() {}",
        "pub fn a() {}",
        "pub(crate) fn a() {}",
        "struct A;",
        "pub enum A {}",
        "impl A {}",
        "impl<T> A<T> {}",
        "pub trait A {}",
        "pub type A = u8;",
        "pub const A: u8 = 1;",
        "static A: u8 = 1;",
        "macro_rules! a { () => {} }",
    ];
    for item in items {
        let file = RustFile::from_source("src/lib.rs", &format!("//! map\n{item}"));
        assert_eq!(barrels(&file).len(), 1, "{item}");
    }
}

#[test]
fn leaves_other_files_alone() {
    let file = RustFile::from_source("src/a.rs", "//! a\npub fn a() {}\npub fn b() {}");
    assert!(barrels(&file).is_empty());
}
