//! The column counts of the embedded permutation.
//!
//! `WIDTH`: the permutation's width, the primitives' own. `SBOX_DEGREE`: x^3.
//! `SBOX_REGISTERS`: none, so a round's S-box output is not a column of its own.
//!
//! `P2_FULL`: the columns of one permutation in the `Poseidon1Cols` layout. `UNREAD`:
//! its last `WIDTH − DIGEST` columns, the output lanes past the digest, which no
//! constraint reads, so no trace holds them. `P2_KEPT`: the columns a trace holds, an
//! even number. `P2`: the permutation columns of one row, half of them. `OUT`: where
//! the output (its first `DIGEST` lanes) starts in the odd row.

use orbinum_primitives::{DIGEST_ELEMS as DIGEST, HALF_FULL_ROUNDS, PARTIAL_ROUNDS};
use p3_poseidon1_air::num_cols;

pub use orbinum_primitives::WIDTH;
pub const SBOX_DEGREE: u64 = 3;
pub const SBOX_REGISTERS: usize = 0;

pub const P2_FULL: usize =
    num_cols::<WIDTH, SBOX_DEGREE, SBOX_REGISTERS, HALF_FULL_ROUNDS, PARTIAL_ROUNDS>();
pub const UNREAD: usize = WIDTH - DIGEST;
pub const P2_KEPT: usize = P2_FULL - UNREAD;
pub const P2: usize = P2_KEPT / 2;
pub const OUT: usize = P2_KEPT - DIGEST - P2;
const _: () = assert!(P2_KEPT.is_multiple_of(2));
