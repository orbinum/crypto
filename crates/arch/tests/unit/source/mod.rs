//! Unit tests of `source`.
//!
//! ```text
//! code_only        literals blanked, code kept
//! crate_dirs       only directories with a manifest, sorted
//! rust_file        header length, barrels, body numbering, crate-relative paths
//! rust_files       recursive, sorted, `.rs` only
//! workspace_root   the directory holding `crates/arch`
//! ```

mod code_only;
mod crate_dirs;
mod rust_file;
mod rust_files;
mod workspace_root;
