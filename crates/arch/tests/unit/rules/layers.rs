//! `layers` with ranks `low` 1, `mid` 2, `high` 3: a `mid` file may name `low` and
//! itself, not `high` nor another rank-2 layer; never the crate root; never an unranked
//! name; groups across lines are read; a name ending in `crate` is not the root;
//! `lib.rs` and test files are skipped.

use orbinum_arch::rules::layers;
use orbinum_arch::source::RustFile;

const RANKS: &[(&str, u8)] = &[("low", 1), ("mid", 2), ("peer", 2), ("high", 3)];

fn check(rel: &str, body: &str) -> Vec<String> {
    layers(
        &RustFile::from_source(rel, &format!("//! a\n{body}")),
        RANKS,
    )
    .iter()
    .map(|violation| violation.message.clone())
    .collect()
}

#[test]
fn passes_lower_layers_and_itself() {
    let body = "use crate::low::Thing;\nuse crate::mid::other;\nfn a() { crate::low::f(); }";
    assert!(check("src/mid/a.rs", body).is_empty());
}

#[test]
fn flags_a_higher_or_equal_layer() {
    assert_eq!(check("src/mid/a.rs", "use crate::high::x;").len(), 1);
    assert_eq!(check("src/mid/a.rs", "use crate::peer::x;").len(), 1);
}

#[test]
fn flags_the_crate_root_and_unranked_names() {
    let found = check("src/mid/a.rs", "use crate::{Thing, helper};");
    assert_eq!(found.len(), 2);
    assert!(found[0].contains("crate root"));
    assert!(found[1].contains("not a layer"));
}

#[test]
fn reads_groups_across_lines() {
    let body = "use crate::{\n    low::a,\n    high::{b, c},\n};";
    let found = check("src/mid/a.rs", body);
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("`high`"));
}

#[test]
fn a_name_ending_in_crate_is_not_the_root() {
    assert!(check(
        "src/mid/mod.rs",
        "mod check_crate;\npub use check_crate::check_crate;"
    )
    .is_empty());
}

#[test]
fn flags_an_unranked_layer() {
    assert_eq!(check("src/other.rs", "fn a() {}").len(), 1);
}

#[test]
fn skips_the_root_and_tests() {
    assert!(check("src/lib.rs", "use crate::high::x;").is_empty());
    assert!(check("tests/unit/mid/a.rs", "use crate::high::x;").is_empty());
}
