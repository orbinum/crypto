//! `P_*`: the periodic selectors of a transfer AIR, one column each, for the
//! transfer's files only. `P_LIMB0 + k` selects a note's range row for limb k.
//! `P_POW` is no selector: it holds the weight `2^l` of an input's level-`l` bit.
//! `P_ROOT0 + i`, then N nullifier selectors, N output-commitment selectors and N
//! selectors of each input's nullifier input row (which pick its tree among the public
//! values) close the list; where each group starts depends on the shape
//! (`Shape::p_nf0`, `p_out_cm0`, `p_nf_in0`, `num_periodic`).

use orbinum_primitives::value::LIMBS;

pub(super) const P_EVEN: usize = 0;
pub(super) const P_OWNER_IN: usize = 1;
pub(super) const P_CHAIN_RIGHT: usize = 2;
pub(super) const P_CHAIN_LEFT: usize = 3;
pub(super) const P_IN_HDR: usize = 4;
pub(super) const P_OUT_HDR: usize = 5;
pub(super) const P_CM_REG: usize = 6;
pub(super) const P_MERKLE_NEXT: usize = 7;
pub(super) const P_NF_IN: usize = 8;
pub(super) const P_NF_RH: usize = 9;
pub(super) const P_SEG: usize = 10;
pub(super) const P_ADD_IN: usize = 11;
pub(super) const P_ADD_OUT: usize = 12;
pub(super) const P_FINAL: usize = 13;
pub(super) const P_TOP: usize = 14;
pub(super) const P_NK_IN: usize = 15;
pub(super) const P_NK_OUT: usize = 16;
pub(super) const P_POW: usize = 17;
pub(super) const P_LIMB0: usize = 18;
pub(super) const P_ROOT0: usize = P_LIMB0 + LIMBS;
