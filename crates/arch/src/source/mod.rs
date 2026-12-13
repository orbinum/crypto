//! Reading a crate's sources.
//!
//! ```text
//! rust_file        RustFile: one file's crate-relative path, its lines, its header
//! rust_files       every `.rs` file under a directory, sorted
//! code_only        a line with its string and character literals blanked out
//! crate_dirs       the crates of a workspace: every directory under `crates/`
//! workspace_root   this workspace's root directory
//! ```

mod code_only;
mod crate_dirs;
mod rust_file;
mod rust_files;
mod workspace_root;

pub use code_only::code_only;
pub use crate_dirs::crate_dirs;
pub use rust_file::RustFile;
pub use rust_files::rust_files;
pub use workspace_root::workspace_root;
