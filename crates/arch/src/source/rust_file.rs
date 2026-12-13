//! `RustFile`: one Rust source file as the rules read it.
//!
//! `rel` is the path inside its crate with `/` separators (`src/note/owner.rs`); `lines`
//! are its lines, numbered from 1 by the rules.
//!
//! `load`: reads `path`, a file inside `crate_dir`.
//!
//! `from_source`: a file from text, for the rules' own tests.
//!
//! `header_len`: how many lines the leading `//!` block spans.
//!
//! `is_barrel`: `lib.rs`, `main.rs` or `mod.rs`: a file that only declares and
//! re-exports.
//!
//! `body`: the lines after the header, with their 1-based numbers.

use std::path::Path;

#[derive(Debug, Clone)]
pub struct RustFile {
    pub rel: String,
    pub lines: Vec<String>,
}

impl RustFile {
    pub fn load(crate_dir: &Path, path: &Path) -> std::io::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        let rel = path
            .strip_prefix(crate_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        Ok(Self::from_source(&rel, &text))
    }

    pub fn from_source(rel: &str, text: &str) -> Self {
        Self {
            rel: rel.to_string(),
            lines: text.lines().map(str::to_string).collect(),
        }
    }

    pub fn header_len(&self) -> usize {
        self.lines
            .iter()
            .take_while(|line| line.starts_with("//!"))
            .count()
    }

    pub fn is_barrel(&self) -> bool {
        matches!(
            self.rel.rsplit('/').next(),
            Some("lib.rs" | "main.rs" | "mod.rs")
        )
    }

    pub fn body(&self) -> impl Iterator<Item = (usize, &str)> {
        self.lines
            .iter()
            .enumerate()
            .skip(self.header_len())
            .map(|(i, line)| (i + 1, line.as_str()))
    }
}
