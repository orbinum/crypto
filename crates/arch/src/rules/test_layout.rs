//! `test_layout`: a crate's tests are two binaries, `tests/unit/main.rs` and
//! `tests/e2e/main.rs`, and every other test file lives under `tests/unit/`,
//! `tests/e2e/` or `tests/support/`.

use super::Violation;
use crate::source::RustFile;

const BINARIES: &[&str] = &["tests/unit/main.rs", "tests/e2e/main.rs"];
const FOLDERS: &[&str] = &["tests/unit/", "tests/e2e/", "tests/support/"];

pub fn test_layout(tests: &[RustFile]) -> Vec<Violation> {
    let mut found: Vec<Violation> = BINARIES
        .iter()
        .filter(|binary| !tests.iter().any(|file| file.rel == **binary))
        .map(|binary| Violation::new(binary, 0, "test_layout", "the test binary is missing"))
        .collect();
    found.extend(
        tests
            .iter()
            .filter(|file| !FOLDERS.iter().any(|folder| file.rel.starts_with(folder)))
            .map(|file| {
                Violation::new(
                    &file.rel,
                    0,
                    "test_layout",
                    "a test outside tests/unit, tests/e2e and tests/support",
                )
            }),
    );
    found
}
