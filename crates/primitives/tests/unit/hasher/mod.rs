//! Unit tests of `hasher`.
//!
//! ```text
//! constants   the round counts, the MDS column and the pinned round constants
//! poseidon1   Hasher: the compression is the truncated permutation, and its traits
//! tag_block   a tag alone in the left block, seen through owner, nullifier, view key
//! ```

mod constants;
mod poseidon1;
mod tag_block;
