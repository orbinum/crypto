//! `barrels`: a barrel (`lib.rs`, `main.rs`, `mod.rs`) declares modules and re-exports
//! them, and holds no item: no `fn`, `struct`, `enum`, `impl`, `trait`, `type`, `const`,
//! `static` or macro, public or not.

use super::Violation;
use crate::source::{code_only, RustFile};

const ITEMS: &[&str] = &[
    "fn ",
    "async fn ",
    "const fn ",
    "unsafe fn ",
    "struct ",
    "enum ",
    "union ",
    "impl ",
    "impl<",
    "unsafe impl",
    "trait ",
    "type ",
    "const ",
    "static ",
    "macro_rules!",
];

pub fn barrels(file: &RustFile) -> Vec<Violation> {
    if !file.is_barrel() {
        return Vec::new();
    }
    file.body()
        .filter(|(_, line)| {
            let code = code_only(line);
            let item = strip_visibility(code.trim_start());
            ITEMS.iter().any(|start| item.starts_with(start))
        })
        .map(|(number, _)| {
            Violation::new(
                &file.rel,
                number,
                "barrels",
                "a barrel holds an item: move it to a file of its own",
            )
        })
        .collect()
}

fn strip_visibility(code: &str) -> &str {
    ["pub(crate) ", "pub(super) ", "pub "]
        .iter()
        .find_map(|prefix| code.strip_prefix(prefix))
        .unwrap_or(code)
}
