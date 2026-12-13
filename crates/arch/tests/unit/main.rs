//! The unit tests of `orbinum-arch`, one file per source file.
//!
//! ```text
//! source   reading files, blanking literals, finding crates
//! rules    each rule on files that follow it and files that break it
//! check    every rule over a small crate on disk
//! support  fixtures (`../support`)
//! ```

#[path = "../support/mod.rs"]
mod support;

mod check;
mod rules;
mod source;
