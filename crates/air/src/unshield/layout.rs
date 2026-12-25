//! Where everything sits in an unshield proof.
//!
//! `AIR_ID`, `CALL_AIR_ID`: name each statement (`Kind`) and its parameters; the
//! node stores them next to the version it activates. `TRACE_ROWS`: the height every proof
//! has, the ZK budget of `PARAMS`. `MAX_PROOF_BYTES`: proofs measure ~160 KB (~163 KB for a
//! call); anything above is refused unread.
//!
//! Main columns: the permutation's first, then the registers SK, NK, CM, NOTE,
//! CHANGE, CARRY, INV, NZ (`CONST_REGS`, constant on every row), the Merkle BIT
//! and SIB, the 26 range bits RB, and POS, the leaf's position rebuilt from the bits.
//!
//! Public values: the root, the nullifier, the amount, the fee, the asset, the change
//! commitment, the recipient, the memo hash and `PV_TREE`, the index of the pool's tree the
//! root belongs to, which the nullifier hashes next to the position.
//!
//! Rows: `R_*` index permutations; permutation `p` reads its input on row
//! `row_in(p) = 2p` and gives its output on `row_out(p) = 2p + 1`. `MIN_ROWS` is
//! what the schedule needs, as a power of two. The range row
//! of NOTE limb k is k; of CHANGE limb k, `R_RANGE_CHANGE0 + k`.
//!
//! `P_*`: the periodic selectors, one column each; `P_LIMB0 + k` selects range
//! row k. `P_POW` is no selector: it holds the weight `2^l` of level `l`'s bit. A call proof adds `P_VIEW_IN`, `P_CALL_HDR` and `P_CALL_OUT` after the
//! plain ones, and its call digest after the plain public values (`PV_CALL`).

use core::ops::Range;

use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::value::{LIMBS, LIMB_BITS};
use orbinum_primitives::DIGEST_ELEMS as DIGEST;

use super::row_out::row_out;
use crate::common::P2;
use crate::config::{rows_for_zk, PARAMS};

pub const AIR_ID: &str = "orbinum/unshield/v2";
pub const CALL_AIR_ID: &str = "orbinum/unshield-call/v2";
pub const TRACE_ROWS: usize = rows_for_zk(PARAMS.num_queries);
pub const MAX_PROOF_BYTES: usize = 256 * 1024;

pub const SK: usize = P2;
pub const NK: usize = SK + DIGEST;
pub const CM: usize = NK + DIGEST;
pub const NOTE: usize = CM + DIGEST;
pub const CHANGE: usize = NOTE + LIMBS;
pub const CARRY: usize = CHANGE + LIMBS;
pub const INV: usize = CARRY + (LIMBS - 1);
pub const NZ: usize = INV + 1;
pub const BIT: usize = NZ + 1;
pub const SIB: usize = BIT + 1;
pub const RB: usize = SIB + DIGEST;
pub const POS: usize = RB + LIMB_BITS;
pub const NUM_COLS: usize = POS + 1;
pub(super) const CONST_REGS: Range<usize> = SK..BIT;

pub const PV_ROOT: usize = 0;
pub const PV_NF: usize = PV_ROOT + DIGEST;
pub const PV_AMOUNT: usize = PV_NF + DIGEST;
pub const PV_FEE: usize = PV_AMOUNT + LIMBS;
pub const PV_ASSET: usize = PV_FEE + LIMBS;
pub const PV_CHANGE_CM: usize = PV_ASSET + 1;
pub const PV_RECIPIENT: usize = PV_CHANGE_CM + DIGEST;
pub const PV_MEMO: usize = PV_RECIPIENT + 16;
pub const PV_TREE: usize = PV_MEMO + 16;
pub const NUM_PV: usize = PV_TREE + 1;
pub const PV_CALL: usize = NUM_PV;

pub const MIN_ROWS: usize = 64;
pub const R_OWNER: usize = 0;
pub const R_HIDDEN: usize = 1;
pub const R_CM: usize = 2;
pub const R_MERKLE0: usize = 3;
pub const R_ROOT: usize = R_MERKLE0 + TREE_DEPTH - 1;
pub const R_NK: usize = R_ROOT + 1;
pub const R_NF_IN: usize = R_NK + 1;
pub const R_NF_OUT: usize = R_NF_IN + 1;
pub const R_CHANGE_OUT: usize = R_NF_OUT + 1;
pub const R_VIEW: usize = R_CHANGE_OUT + 1;
pub const R_CALL: usize = R_VIEW + 1;
pub const R_RANGE_CHANGE0: usize = LIMBS;
const _: () = assert!(row_out(R_CALL) < MIN_ROWS && MIN_ROWS <= TRACE_ROWS);

pub(super) const P_OWNER_IN: usize = 0;
pub(super) const P_CHAIN_RIGHT: usize = 1;
pub(super) const P_CHAIN_LEFT: usize = 2;
pub(super) const P_NOTE_HDR: usize = 3;
pub(super) const P_CHANGE_HDR: usize = 4;
pub(super) const P_CM_OUT: usize = 5;
pub(super) const P_MERKLE_NEXT: usize = 6;
pub(super) const P_ROOT_OUT: usize = 7;
pub(super) const P_NF_IN: usize = 8;
pub(super) const P_NF_OUT: usize = 9;
pub(super) const P_CHANGE_OUT: usize = 10;
pub(super) const P_TOP: usize = 11;
pub(super) const P_LIMB0: usize = 12;
pub(super) const P_NF_RH: usize = P_LIMB0 + 2 * LIMBS;
pub(super) const P_NK_IN: usize = P_NF_RH + 1;
pub(super) const P_NK_OUT: usize = P_NK_IN + 1;
pub(super) const P_POW: usize = P_NK_OUT + 1;
pub(super) const P_EVEN: usize = P_POW + 1;
pub(super) const NUM_PERIODIC: usize = P_EVEN + 1;
pub(super) const P_VIEW_IN: usize = NUM_PERIODIC;
pub(super) const P_CALL_HDR: usize = P_VIEW_IN + 1;
pub(super) const P_CALL_OUT: usize = P_CALL_HDR + 1;
pub(super) const NUM_PERIODIC_CALL: usize = P_CALL_OUT + 1;
