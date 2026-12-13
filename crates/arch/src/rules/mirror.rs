//! `mirror`: `tests/unit/<path>.rs` tests `src/<path>.rs`. A unit test file whose source
//! file does not exist is a violation, and so is a source file with behaviour (a `fn`)
//! and no unit test file, unless its path starts with one of `exempt` (the crate's
//! entries in `policy::UNIT_TEST_EXEMPT`). Barrels on either side are skipped.

use super::Violation;
use crate::source::{code_only, RustFile};

pub fn mirror(src: &[RustFile], unit: &[RustFile], exempt: &[&str]) -> Vec<Violation> {
    let mut found = Vec::new();
    for test in unit.iter().filter(|file| !file.is_barrel()) {
        let Some(path) = test.rel.strip_prefix("tests/unit/") else {
            continue;
        };
        let source = format!("src/{path}");
        if !src.iter().any(|file| file.rel == source) {
            found.push(Violation::new(
                &test.rel,
                0,
                "mirror",
                format!("tests `{source}`, which does not exist"),
            ));
        }
    }
    for file in src.iter().filter(|file| !file.is_barrel()) {
        if exempt.iter().any(|prefix| file.rel.starts_with(prefix)) || !has_behaviour(file) {
            continue;
        }
        let Some(path) = file.rel.strip_prefix("src/") else {
            continue;
        };
        let test = format!("tests/unit/{path}");
        if !unit.iter().any(|candidate| candidate.rel == test) {
            found.push(Violation::new(
                &file.rel,
                0,
                "mirror",
                format!("has behaviour and no unit test: `{test}`"),
            ));
        }
    }
    found
}

fn has_behaviour(file: &RustFile) -> bool {
    file.body().any(|(_, line)| {
        let code = code_only(line);
        code.contains("fn ") && !code.trim_start().starts_with("#[")
    })
}
