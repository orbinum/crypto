//! `rust_files` walks a directory recursively and returns its `.rs` files sorted, and
//! nothing for a directory that does not exist.

use crate::support::temp_tree;
use orbinum_arch::source::rust_files;

#[test]
fn finds_every_rust_file_sorted() {
    let root = temp_tree(
        "rust-files",
        &[
            ("src/b.rs", ""),
            ("src/a/mod.rs", ""),
            ("src/a/c.rs", ""),
            ("src/readme.md", ""),
        ],
    );
    let found: Vec<String> = rust_files(&root.join("src"))
        .iter()
        .map(|path| {
            path.strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    assert_eq!(found, ["src/a/c.rs", "src/a/mod.rs", "src/b.rs"]);
}

#[test]
fn nothing_for_a_missing_directory() {
    let root = temp_tree("rust-files-missing", &[]);
    assert!(rust_files(&root.join("absent")).is_empty());
}
