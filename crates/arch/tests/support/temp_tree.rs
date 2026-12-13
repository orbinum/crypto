//! `temp_tree`: a fresh directory under the system's temporary one, named by `label` and
//! the process, holding `files` (path relative to it, contents). An existing one of the
//! same name is replaced.

use std::path::PathBuf;

pub fn temp_tree(label: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("orbinum-arch-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (path, contents) in files {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().expect("a file has a parent")).expect("mkdir");
        std::fs::write(full, contents).expect("write");
    }
    root
}
