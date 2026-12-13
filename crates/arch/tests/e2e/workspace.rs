//! Each crate of the workspace has no violation, one test per crate so that a refactor
//! can run its own (`cargo test -p orbinum-arch --test e2e <crate>`). Every crate
//! under `crates/` is in the policy, so a new crate cannot skip the rules.
//!
//! `assert_follows`: the crate at `crates/<name>` has no violation; the failure lists
//! them all, one per line.

use orbinum_arch::check::check_crate;
use orbinum_arch::policy::LAYERS;
use orbinum_arch::source::{crate_dirs, workspace_root};

fn assert_follows(name: &str) {
    let found = check_crate(&workspace_root().join("crates").join(name));
    let listed: Vec<String> = found.iter().map(ToString::to_string).collect();
    assert!(
        found.is_empty(),
        "{} violation(s) in crates/{name}:\n{}",
        found.len(),
        listed.join("\n")
    );
}

#[test]
fn every_crate_is_in_the_policy() {
    for dir in crate_dirs(&workspace_root()) {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        assert!(
            LAYERS.iter().any(|(crate_name, _)| *crate_name == name),
            "crates/{name} has no layers in crates/arch/src/policy.rs"
        );
    }
}

#[test]
fn primitives() {
    assert_follows("primitives");
}

#[test]
fn keys() {
    assert_follows("keys");
}

#[test]
fn memo() {
    assert_follows("memo");
}

#[test]
fn air() {
    assert_follows("air");
}

#[test]
fn wasm() {
    assert_follows("wasm");
}

#[test]
fn arch() {
    assert_follows("arch");
}
