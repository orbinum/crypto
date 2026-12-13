//! `mirror` flags a unit test whose source does not exist and a source file with
//! behaviour and no unit test; it passes a table of constants, an exempt path and
//! barrels.

use orbinum_arch::rules::mirror;
use orbinum_arch::source::RustFile;

fn file(rel: &str, body: &str) -> RustFile {
    RustFile::from_source(rel, &format!("//! a\n{body}"))
}

#[test]
fn passes_a_mirrored_crate() {
    let src = [
        file("src/lib.rs", "pub mod a;"),
        file("src/a/b.rs", "pub fn b() {}"),
        file("src/a/table.rs", "pub const X: u8 = 1;"),
    ];
    let unit = [
        file("tests/unit/main.rs", "mod a;"),
        file("tests/unit/a/b.rs", ""),
    ];
    assert!(mirror(&src, &unit, &[]).is_empty());
}

#[test]
fn flags_an_orphan_test_and_an_untested_file() {
    let src = [file("src/a/b.rs", "pub fn b() {}")];
    let unit = [file("tests/unit/a/gone.rs", "")];
    let found = mirror(&src, &unit, &[]);
    let files: Vec<&str> = found
        .iter()
        .map(|violation| violation.file.as_str())
        .collect();
    assert_eq!(files, ["tests/unit/a/gone.rs", "src/a/b.rs"]);
}

#[test]
fn passes_an_exempt_path() {
    let src = [file("src/bindings/keys.rs", "pub fn keys() {}")];
    assert!(mirror(&src, &[], &["src/bindings/"]).is_empty());
}
