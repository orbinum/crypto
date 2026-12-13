//! The workspace's architecture rules (`docs/development/architecture.md`), checked over source text.
//!
//! ```text
//! policy   each crate's layers, bottom-up, and the exceptions the rules allow
//! source   reading a crate: its Rust files, their header and their code
//! rules    one rule per file, each turning a file (or a crate's files) into violations
//! check    every rule over one crate
//! ```

#![forbid(unsafe_code)]

pub mod check;
pub mod policy;
pub mod rules;
pub mod source;
