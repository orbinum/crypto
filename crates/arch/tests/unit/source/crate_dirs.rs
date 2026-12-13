//! `crate_dirs` lists the directories under `crates/` that hold a `Cargo.toml`, sorted,
//! and nothing for a workspace without `crates/`.

use crate::support::temp_tree;
use orbinum_arch::source::crate_dirs;

#[test]
fn lists_only_directories_with_a_manifest() {
    let root = temp_tree(
        "crate-dirs",
        &[
            ("crates/b/Cargo.toml", ""),
            ("crates/a/Cargo.toml", ""),
            ("crates/notes/readme.md", ""),
        ],
    );
    let names: Vec<String> = crate_dirs(&root)
        .iter()
        .map(|dir| dir.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["a", "b"]);
}

#[test]
fn nothing_without_crates() {
    let root = temp_tree("crate-dirs-empty", &[("Cargo.toml", "")]);
    assert!(crate_dirs(&root).is_empty());
}
