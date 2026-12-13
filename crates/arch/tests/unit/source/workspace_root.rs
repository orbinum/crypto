//! `workspace_root` is the directory that holds `crates/arch` and the workspace manifest.

use orbinum_arch::source::workspace_root;

#[test]
fn holds_this_crate_and_the_workspace_manifest() {
    let root = workspace_root();
    assert!(root
        .join("crates")
        .join("arch")
        .join("Cargo.toml")
        .is_file());
    assert!(root.join("Cargo.toml").is_file());
}
