//! The rules of `docs/development/architecture.md`, one per file. Each reads files and returns what it
//! found wrong, nothing when the files follow it.
//!
//! ```text
//! violation        Violation: the file, the line, the rule and what is wrong
//! header           a file starts with its `//!` header
//! comments         no comment but the header: no `///`, `//` or `/* */`
//! barrels          `lib.rs`, `main.rs` and `mod.rs` hold no item
//! responsibility   a source file holds one public item (constants excepted)
//! layers           a layer imports only from lower layers, never from the crate root
//! mirror           unit tests mirror `src/`, and every file with behaviour has one
//! forbid_unsafe    `lib.rs` forbids `unsafe`
//! test_layout      tests live in `tests/unit`, `tests/e2e` or `tests/support`
//! ```

mod barrels;
mod comments;
mod forbid_unsafe;
mod header;
mod layers;
mod mirror;
mod responsibility;
mod test_layout;
mod violation;

pub use barrels::barrels;
pub use comments::comments;
pub use forbid_unsafe::forbid_unsafe;
pub use header::header;
pub use layers::layers;
pub use mirror::mirror;
pub use responsibility::responsibility;
pub use test_layout::test_layout;
pub use violation::Violation;
