//! `check_crate` over a small crate on disk named `keys` (ranked `xwing` 1, `address` 2):
//! the clean crate has no violation; breaking it once per rule makes each rule report.
//! A crate missing from the policy is a violation too.

use crate::support::{temp_tree, SL};
use orbinum_arch::check::check_crate;

fn clean() -> Vec<(String, String)> {
    [
        (
            "src/lib.rs",
            "//! k\n#![forbid(unsafe_code)]\npub mod address;\npub mod xwing;",
        ),
        ("src/xwing/mod.rs", "//! x\nmod key;\npub use key::key;"),
        ("src/xwing/key.rs", "//! key\npub fn key() -> u8 { 1 }"),
        (
            "src/address.rs",
            "//! a\nuse crate::xwing::key;\npub fn address() -> u8 { key() }",
        ),
        ("tests/unit/main.rs", "//! u\nmod address;\nmod xwing;"),
        ("tests/unit/xwing/mod.rs", "//! x\nmod key;"),
        ("tests/unit/xwing/key.rs", "//! t\n#[test]\nfn key() {}"),
        ("tests/unit/address.rs", "//! t\n#[test]\nfn address() {}"),
        ("tests/e2e/main.rs", "//! e"),
    ]
    .iter()
    .map(|(path, text)| (format!("crates/keys/{path}"), text.to_string()))
    .collect()
}

fn rules_reported(label: &str, files: &[(String, String)]) -> Vec<&'static str> {
    let refs: Vec<(&str, &str)> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let root = temp_tree(label, &refs);
    let mut rules: Vec<&'static str> = check_crate(&root.join("crates").join("keys"))
        .iter()
        .map(|violation| violation.rule)
        .collect();
    rules.sort_unstable();
    rules.dedup();
    rules
}

fn replace(files: &mut [(String, String)], path: &str, text: String) {
    let entry = files
        .iter_mut()
        .find(|(p, _)| p.ends_with(path))
        .expect("a file of the fixture");
    entry.1 = text;
}

#[test]
fn a_clean_crate_has_no_violation() {
    assert!(rules_reported("check-clean", &clean()).is_empty());
}

#[test]
fn every_rule_reports_its_own_break() {
    let mut files = clean();
    replace(
        &mut files,
        "src/xwing/key.rs",
        format!("pub fn key() -> u8 {{ 1 }} {SL} one"),
    );
    replace(
        &mut files,
        "src/xwing/mod.rs",
        "//! x\nmod key;\npub use key::key;\nfn extra() {}".into(),
    );
    replace(
        &mut files,
        "src/address.rs",
        "//! a\nuse crate::xwing::key;\npub fn address() -> u8 { key() }\npub fn two() {}".into(),
    );
    replace(
        &mut files,
        "src/lib.rs",
        "//! k\npub mod address;\npub mod xwing;".into(),
    );
    files.push((
        "crates/keys/src/derive.rs".into(),
        "//! d\nuse crate::address::address;\npub fn derive() {}".into(),
    ));
    files.push(("crates/keys/tests/loose.rs".into(), "//! l".into()));
    assert_eq!(
        rules_reported("check-broken", &files),
        [
            "barrels",
            "comments",
            "forbid_unsafe",
            "header",
            "layers",
            "mirror",
            "responsibility",
            "test_layout"
        ]
    );
}

#[test]
fn a_crate_missing_from_the_policy_is_a_violation() {
    let root = temp_tree("check-unknown", &[("crates/unknown/src/lib.rs", "//! u")]);
    let found = check_crate(&root.join("crates").join("unknown"));
    assert!(found.iter().any(|violation| violation.rule == "layers"));
}
