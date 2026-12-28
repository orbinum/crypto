//! Unshield: spend one note, pay `amount` out of the pool to a public recipient,
//! pay `fee`, and keep the rest as a change note.
//!
//! ```text
//! kind              plain or call statement, and what each adds
//! layout            columns, public values, the row schedule and its selectors
//! row_in            the row a permutation reads its input on
//! row_out           the row a permutation gives its output on
//! air               the constraints
//! statement_error   why a statement is refused
//! unshield_public   the public statement and its public values
//! witness_error     why a witness is refused
//! unshield_witness  an honest unshield, in integer form
//! raw               the field form a trace is built from
//! trace             the trace of a field-form witness
//! row_output        a permutation's output in an unshield trace, for tests
//! prove_error       ProveError over the unshield's witness errors
//! verify_error      VerifyError over the unshield's statement errors
//! prove             the wallet's entry point
//! verifier          Verifier: both AIRs built once, and the runtime's check
//! verify            the runtime's check, with a Verifier built for the call
//! ```
//!
//! One Poseidon1 permutation per two rows (`row_in(p)`, `row_out(p)`). The
//! schedule of hash calls is fixed, so each permutation's role comes from
//! periodic selector columns (public, never committed):
//!
//! ```text
//! row  0      owner = C(tag(OWNER), SK)
//! row  1      hid   = C(owner, blinding)                  ← owner chained from row 0
//! row  2      cm    = C(hdr(NOTE, asset), hid)  out == CM ← hid chained from row 1
//! rows 3..22  node  = merkle(cur, SIB, BIT)               ← cur chained from the row above
//! row 22                                        out == ROOT (public)
//! row 23      nk    = C(tag(NK), SK)            out == NK
//! row 24      u     = C([NF, POS, TREE, 0…], CM)
//! row 25      nf    = C(u, NK)                  out == NULLIFIER (public)
//! row 26      ccm   = C(hdr(CHANGE, asset), change_hidden)
//!                                               NZ·(out − CHANGE_CM) == 0, (1 − NZ)·CHANGE_CM == 0
//! row 27      view  = C(tag(VIEW), SK)                    (Kind::Call only)
//! row 28      call  = C(view, [CALL, index, 0…])  out == CALL (public)
//! then        padding (valid permutations of zero, unconstrained otherwise)
//! ```
//!
//! Registers held constant on every row: SK, NK, CM, NOTE limbs, CHANGE limbs, CARRY,
//! INV, NZ. Conservation `NOTE = AMOUNT + FEE + CHANGE` is checked limb by limb
//! with carries bounded to {0, 1, 2}; without that bound it would only hold
//! modulo p (the `rejects_conservation_modulo_p` test). NOTE and CHANGE limbs are
//! range-checked by a 26-bit decomposition on rows 0..9.
//!
//! The change's `hidden = C(owner, blinding)` is a free witness: the AIR never
//! constrained the recipient's owner or blinding, so hashing them in the trace
//! would add a row and no soundness.
//!
//! `recipient` and `memo_hash` are public values the AIR never reads: the
//! Fiat–Shamir transcript absorbs every public value before any challenge, so
//! they are bound all the same (tested).

mod air;
mod kind;
mod layout;
mod prove;
mod prove_error;
mod raw;
mod row_in;
mod row_out;
mod row_output;
mod statement_error;
mod trace;
mod unshield_public;
mod unshield_witness;
mod verifier;
mod verify;
mod verify_error;
mod witness_error;

pub use crate::common::bytes_to_limbs16;
pub use air::UnshieldAir;
pub use kind::Kind;
pub use layout::*;
pub use prove::prove;
pub use prove_error::ProveError;
pub use raw::RawUnshield;
pub use row_in::row_in;
pub use row_out::row_out;
pub use row_output::row_output;
pub use statement_error::StatementError;
pub use unshield_public::UnshieldPublic;
pub use unshield_witness::UnshieldWitness;
pub use verifier::Verifier;
pub use verify::verify;
pub use verify_error::VerifyError;
pub use witness_error::WitnessError;
