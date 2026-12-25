//! Where everything sits in a transfer proof, per `Shape` (whose methods place the
//! columns and public values that grow with N).
//!
//! `INPUT_PERMS`, `OUTPUT_PERMS`: the permutations of an input's and of an output's
//! segment. `R_*`: an input's permutations, from the first of its segment.
//!
//! `MAX_PROOF_BYTES`: proofs measure ~161 KB (N = 2) to ~207 KB (N = 8); anything
//! above is refused unread.
//!
//! Main columns: the permutation's half row (`P2`), then the segment registers
//! SK, NK, CM, LIMB, INV, NZ (`SEG_REGS`), the accumulators ACC_IN and ACC_OUT, the
//! carry bits CB (a carry is stored as `carry + carry_offset`), the Merkle BIT and
//! SIB, the 26 range bits RB, and POS, an input's leaf position rebuilt from its bits.
//!
//! Public values: ROOT_i, then NF_i, then CM_j (12 elements each, N of each), the
//! asset, the fee limbs, the memo hash and TREE_i, the index of the pool's tree ROOT_i
//! belongs to, which NF_i hashes.
//!
//! `RANGE_OFFSET_IN`, `RANGE_OFFSET_OUT`: how far into its segment a note's range
//! rows start. Each limb equation holds over the integers only while
//! |ACC_OUT + fee + c_in − ACC_IN − c_out·2^26| < p; the largest side is
//! (N + 1 + offset)·2^26 + offset, for the largest shape, and a note's range rows
//! fit inside its segment (both checked at compile time).

use core::ops::Range;

use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::value::{LIMBS, LIMB_BITS};
use orbinum_primitives::DIGEST_ELEMS as DIGEST;

use super::shape::Shape;
use crate::common::P2;

pub const MAX_PROOF_BYTES: usize = 256 * 1024;

pub const INPUT_PERMS: usize = 3 + TREE_DEPTH + 3;
pub const OUTPUT_PERMS: usize = 3;
pub const R_OWNER: usize = 0;
pub const R_HIDDEN: usize = 1;
pub const R_CM: usize = 2;
pub const R_MERKLE0: usize = 3;
pub const R_ROOT: usize = R_MERKLE0 + TREE_DEPTH - 1;
pub const R_NK: usize = R_ROOT + 1;
pub const R_NF_IN: usize = R_NK + 1;
pub const R_NF_OUT: usize = R_NF_IN + 1;
pub const RANGE_OFFSET_IN: usize = 2;
pub const RANGE_OFFSET_OUT: usize = 1;

pub const SK: usize = P2;
pub const NK: usize = SK + DIGEST;
pub const CM: usize = NK + DIGEST;
pub const LIMB: usize = CM + DIGEST;
pub const INV: usize = LIMB + LIMBS;
pub const NZ: usize = INV + 1;
pub const SEG_REGS: Range<usize> = SK..NZ + 1;
pub const ACC_IN: usize = NZ + 1;
pub const ACC_OUT: usize = ACC_IN + LIMBS;
pub const CB: usize = ACC_OUT + LIMBS;

const _: () = {
    let s = Shape::N8;
    let p: u64 = 0x7f00_0001;
    let off = s.carry_offset() as u64;
    assert!((s.notes() as u64 + 1 + off) * (1 << LIMB_BITS) + off < p);
    assert!(RANGE_OFFSET_OUT + LIMBS <= 2 * OUTPUT_PERMS);
    assert!(RANGE_OFFSET_IN + LIMBS <= 2 * INPUT_PERMS);
};
