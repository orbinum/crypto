//! `crate_dirs`: the crates of the workspace at `root`: every directory under `crates/`
//! that holds a `Cargo.toml`, sorted.

use std::path::{Path, PathBuf};

pub fn crate_dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root.join("crates"))
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.join("Cargo.toml").is_file())
                .collect()
        })
        .unwrap_or_default();
    dirs.sort();
    dirs
}
