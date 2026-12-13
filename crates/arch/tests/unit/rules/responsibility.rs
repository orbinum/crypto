//! `responsibility` passes one public item with its impls, constants, private helpers and
//! nested items, and flags a second public item, naming both; barrels are skipped.

use orbinum_arch::rules::responsibility;
use orbinum_arch::source::RustFile;

fn check(text: &str) -> Vec<String> {
    responsibility(&RustFile::from_source(
        "src/a.rs",
        &format!("//! a\n{text}"),
    ))
    .iter()
    .map(|violation| violation.message.clone())
    .collect()
}

#[test]
fn passes_one_item_with_its_impls_and_helpers() {
    let text = [
        "pub const SIZE: usize = 3;",
        "pub const OTHER: usize = 4;",
        "pub struct A;",
        "impl A {",
        "    pub fn new() -> Self { A }",
        "    pub fn size(&self) -> usize { SIZE }",
        "}",
        "fn helper() {}",
    ]
    .join("\n");
    assert!(check(&text).is_empty());
}

#[test]
fn flags_a_second_public_item() {
    let found = check("pub fn a() {}\npub(crate) struct B;\nfn c() {}");
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("a, B"), "{}", found[0]);
}

#[test]
fn counts_every_kind_of_item() {
    for second in [
        "pub enum E {}",
        "pub trait T {}",
        "pub type T = u8;",
        "pub const fn f() {}",
    ] {
        assert_eq!(
            check(&format!("pub fn a() {{}}\n{second}")).len(),
            1,
            "{second}"
        );
    }
}

#[test]
fn skips_barrels() {
    let file = RustFile::from_source("src/lib.rs", "//! a\npub fn a() {}\npub fn b() {}");
    assert!(responsibility(&file).is_empty());
}
