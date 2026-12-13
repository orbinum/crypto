//! The unit tests of `orbinum-wasm`, one file per source file of `api`. The
//! bindings only run inside wasm (`crates/arch` exempts them): the npm package's own
//! tests run them. Every function is checked against the crate it forwards to, and
//! every refusal by its message, the text a JS `Error` carries.
//!
//! ```text
//! api       the encodings, the errors, keys, call accounts, memos, notes, paths, and
//!           the unshield and transfer witnesses, statements and entry points
//! support   fixtures (`../support`)
//! ```

#[path = "../support/mod.rs"]
mod support;

mod api;
