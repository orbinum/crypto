//! The protocol's hash: Poseidon1 over KoalaBear, width 24, S-box x^3, 4 + 4 full
//! rounds and 40 partial (`round_constants`), and the compression
//! `C(l, r) = Poseidon1([l ‖ r])[0..12]`, Plonky3's `TruncatedPermutation`.
//!
//! Poseidon1, not Poseidon2: its MDS linear layers are what ePrint 2026/306's
//! round skips cannot use, and the instance the Ethereum Foundation's Poseidon
//! initiative studies. Width 24 for a 12-element digest (~372 bits, ~124 bits
//! against generic quantum collision search); 40 partial rounds where the
//! specification asks for 23, a margin against the published reduced-round
//! attacks.
//!
//! ```text
//! params      the width and the round counts
//! perm        Perm: Plonky3's Poseidon1 permutation at this width
//! constants   the permutation's parameters, as both the native hash and the AIR build it
//! poseidon1   Hasher: the permutation and the compression C
//! tag_block   a block holding only a domain tag
//! ```

mod constants;
mod params;
mod perm;
mod poseidon1;
mod tag_block;

pub use constants::constants;
pub use params::{HALF_FULL_ROUNDS, PARTIAL_ROUNDS, WIDTH};
pub use perm::Perm;
pub use poseidon1::Hasher;
pub(crate) use tag_block::tag_block;
