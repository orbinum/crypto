//! `responsibility`: a source file holds at most one public item: one `fn`, or one type
//! (`struct`, `enum`, `trait`, `type`) with its `impl`s. Public constants do not count:
//! a table of constants that describe one thing together is one responsibility. Items
//! are counted at the top level only; barrels are left to `barrels`.

use super::Violation;
use crate::source::RustFile;

const ITEMS: &[&str] = &[
    "fn ",
    "async fn ",
    "const fn ",
    "unsafe fn ",
    "struct ",
    "enum ",
    "union ",
    "trait ",
    "type ",
];

pub fn responsibility(file: &RustFile) -> Vec<Violation> {
    if file.is_barrel() {
        return Vec::new();
    }
    let items: Vec<(usize, String)> = file
        .body()
        .filter_map(|(number, line)| public_item(line).map(|name| (number, name)))
        .collect();
    if items.len() <= 1 {
        return Vec::new();
    }
    let names: Vec<&str> = items.iter().map(|(_, name)| name.as_str()).collect();
    vec![Violation::new(
        &file.rel,
        items[1].0,
        "responsibility",
        format!(
            "{} public items ({}): one per file",
            items.len(),
            names.join(", ")
        ),
    )]
}

fn public_item(line: &str) -> Option<String> {
    let rest = ["pub(crate) ", "pub "]
        .iter()
        .find_map(|prefix| line.strip_prefix(prefix))?;
    let after = ITEMS.iter().find_map(|kind| rest.strip_prefix(kind))?;
    let name: String = after
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    Some(name)
}
