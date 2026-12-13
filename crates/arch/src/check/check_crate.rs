//! `check_crate`: the violations of the crate at `crate_dir`, named by its directory:
//! `header`, `comments` and `barrels` over its sources, tests and examples;
//! `responsibility` and `layers` over its sources; `mirror` between its sources and its
//! unit tests; `forbid_unsafe` on its `lib.rs` unless `policy::UNSAFE_ALLOWED` lists it;
//! `test_layout` over its tests. A crate missing from `policy::LAYERS` is a violation.

use std::path::Path;

use crate::policy::{LAYERS, UNIT_TEST_EXEMPT, UNSAFE_ALLOWED};
use crate::rules::{
    barrels, comments, forbid_unsafe, header, layers, mirror, responsibility, test_layout,
    Violation,
};
use crate::source::{rust_files, RustFile};

pub fn check_crate(crate_dir: &Path) -> Vec<Violation> {
    let name = crate_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let load = |folder: &str| -> Vec<RustFile> {
        rust_files(&crate_dir.join(folder))
            .iter()
            .filter_map(|path| RustFile::load(crate_dir, path).ok())
            .collect()
    };
    let src = load("src");
    let tests = load("tests");
    let examples = load("examples");

    let mut found = Vec::new();
    for file in src.iter().chain(&tests).chain(&examples) {
        found.extend(header(file));
        found.extend(comments(file));
        found.extend(barrels(file));
    }
    match LAYERS.iter().find(|(crate_name, _)| *crate_name == name) {
        Some((_, ranks)) => {
            for file in &src {
                found.extend(responsibility(file));
                found.extend(layers(file, ranks));
            }
        }
        None => found.push(Violation::new(
            &name,
            0,
            "layers",
            "the crate has no layers in crates/arch/src/policy.rs",
        )),
    }
    let unit: Vec<RustFile> = tests
        .iter()
        .filter(|file| file.rel.starts_with("tests/unit/"))
        .cloned()
        .collect();
    let exempt: Vec<&str> = UNIT_TEST_EXEMPT
        .iter()
        .filter(|(crate_name, _)| *crate_name == name)
        .map(|(_, prefix)| *prefix)
        .collect();
    found.extend(mirror(&src, &unit, &exempt));
    if !UNSAFE_ALLOWED.contains(&name.as_str()) {
        if let Some(lib) = src.iter().find(|file| file.rel == "src/lib.rs") {
            found.extend(forbid_unsafe(lib));
        }
    }
    found.extend(test_layout(&tests));
    found
}
