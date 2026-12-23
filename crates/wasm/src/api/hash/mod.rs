//! The Poseidon1 hasher every function here hashes with.
//!
//! ```text
//! hasher   hasher: one `Hasher` for the module, built on first use
//! ```

mod hasher;

pub use hasher::hasher;
