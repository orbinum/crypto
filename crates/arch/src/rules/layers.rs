//! `layers`: a source file of layer `L` (the first segment of its path under `src/`)
//! names, through `crate::`, only layers ranked below `L` (or `L` itself), and always by
//! the layer: `crate::digest::Digest`, never `crate::Digest`, which reads the crate root's
//! re-exports, the consumers' door. `ranks` is the crate's table from `policy::LAYERS`;
//! a layer missing from it is a violation. `lib.rs` is the root and is not checked.
//! Groups (`crate::{a, b::C}`) are read across lines; `crate::` counts only where it
//! starts a word, so `check_crate::run` is not a path from the root.

use super::Violation;
use crate::source::{code_only, RustFile};

pub fn layers(file: &RustFile, ranks: &[(&str, u8)]) -> Vec<Violation> {
    let Some(path) = file.rel.strip_prefix("src/") else {
        return Vec::new();
    };
    if path == "lib.rs" {
        return Vec::new();
    }
    let layer = path
        .split('/')
        .next()
        .unwrap_or(path)
        .trim_end_matches(".rs");
    let rank_of = |name: &str| ranks.iter().find(|(n, _)| *n == name).map(|(_, r)| *r);
    let Some(own) = rank_of(layer) else {
        return vec![Violation::new(
            &file.rel,
            0,
            "layers",
            format!("layer `{layer}` is not ranked in crates/arch/src/policy.rs"),
        )];
    };
    let body: Vec<(usize, String)> = file
        .body()
        .map(|(number, line)| (number, code_only(line)))
        .collect();
    let text: String = body
        .iter()
        .map(|(_, code)| code.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let line_of = |offset: usize| {
        let newlines = text[..offset].matches('\n').count();
        body.get(newlines).map(|(number, _)| *number).unwrap_or(0)
    };
    let mut found = Vec::new();
    for (offset, _) in text.match_indices("crate::") {
        let starts_a_word = text[..offset]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        if !starts_a_word {
            continue;
        }
        let start = offset + "crate::".len();
        for name in targets(&text[start..]) {
            let line = line_of(offset);
            if name.starts_with(|c: char| c.is_uppercase()) {
                found.push(Violation::new(
                    &file.rel,
                    line,
                    "layers",
                    format!("`crate::{name}` reads the crate root: import it from its layer"),
                ));
                continue;
            }
            if name == layer {
                continue;
            }
            match rank_of(&name) {
                None => found.push(Violation::new(
                    &file.rel,
                    line,
                    "layers",
                    format!("`crate::{name}` is not a layer: import it from its layer"),
                )),
                Some(rank) if rank >= own => found.push(Violation::new(
                    &file.rel,
                    line,
                    "layers",
                    format!(
                        "layer `{layer}` (rank {own}) imports `{name}` (rank {rank}): only lower layers"
                    ),
                )),
                Some(_) => {}
            }
        }
    }
    found
}

fn targets(after: &str) -> Vec<String> {
    if let Some(group) = after.strip_prefix('{') {
        let mut depth = 0usize;
        let mut end = group.len();
        for (i, c) in group.char_indices() {
            match c {
                '{' => depth += 1,
                '}' if depth == 0 => {
                    end = i;
                    break;
                }
                '}' => depth -= 1,
                _ => {}
            }
        }
        split_top_level(&group[..end])
            .into_iter()
            .filter_map(|part| first_segment(part.trim()))
            .collect()
    } else {
        first_segment(after).into_iter().collect()
    }
}

fn split_top_level(group: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0;
    for (i, c) in group.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&group[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&group[start..]);
    parts
}

fn first_segment(path: &str) -> Option<String> {
    let name: String = path
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    (!name.is_empty() && name != "self").then_some(name)
}
