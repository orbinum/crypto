//! Private transfer, N → N for N ∈ {2, 4, 8}: N input notes become N output notes
//! and a fee. Each size is its own AIR (`Shape`); a wallet pads a smaller payment to
//! the smallest shape that fits, with value-0 inputs and outputs, so a transaction
//! shows its shape and not how many of its notes are real.
//!
//! ```text
//! layout              columns, public values, the row schedule and its range rows
//! shape               the shapes, and where each puts what grows with N
//! row_in              the row a permutation reads its input on
//! row_out             the row a permutation gives its output on
//! selectors           the periodic selectors
//! air                 the constraints
//! statement_error     why a statement is refused
//! transfer_public     the public statement, its public values and the checks the
//!                     circuit leaves to it
//! input_note          a note being spent
//! output_note         a note created
//! witness_error       why a witness is refused
//! transfer_witness    an honest transfer, in integer form
//! raw                 the field form a trace is built from
//! trace               the trace of a field-form witness
//! row_output          a permutation's output in a transfer trace, for tests
//! prove_error         ProveError over the transfer's witness errors
//! verify_error        VerifyError over the transfer's statement errors
//! prove               the wallet's entry point
//! verify_with         the check against an AIR already built
//! verify              the runtime's check, building the AIR it needs
//! verifier            Verifier: the three AIRs built once
//! ```
//!
//! - Each real input is proven against its own root (the notes may sit in
//!   different trees) and reveals its nullifier.
//! - An input of value 0 is a dummy: it proves no membership, but reveals its
//!   nullifier as a real input does, from its own key and blinding, so the
//!   statement does not show how many inputs are real. Its root is free: the
//!   pallet requires every root to be known, and a wallet repeats its real
//!   input's. Outputs backed by dummies alone are worth nothing: their values and
//!   the fee sum to zero, and the pallet charges a fee.
//! - Nullifiers are public, so their distinctness is checked by the statement
//!   (and the pallet), not the circuit: the same note twice gives the same
//!   nullifier. A dummy's cannot be made another note's without that note's key.
//! - `Σ in = Σ out + fee` over the integers, every value u128.
//!
//! Every permutation spans two rows (`common::permutation`). Input i takes the 26
//! permutations from `26·i`; output j the permutation `26·N + 3·j` and two of
//! padding (its header row and five range rows); then one final row:
//!
//! ```text
//! input i, permutation +0   owner = C(tag(OWNER), SK)
//!                      +1   hid   = C(owner, blinding)
//!                      +2   cm    = C(hdr(NOTE, LIMB, asset), hid)   out == CM
//!                      +3…  Merkle, 20 levels         +22: NZ·(out − ROOT_i) == 0
//!                      +23  nk    = C(tag(NK), SK)    out == NK
//!                      +24  u     = C([NF, POS, TREE, 0…], CM)
//!                      +25  nf    = C(u, NK)          out == NF_i
//! output j                  C(hdr(NOTE, LIMB, asset), hidden_j) == CM_j
//! final row                 conservation
//! ```
//!
//! Registers are per segment: SK, NK, CM, LIMB (the note's five limbs), INV and NZ hold
//! one value across the rows of each note's segment, so the width does not grow
//! with N. Conservation accumulates: ACC_IN and ACC_OUT start at zero and add each
//! note's limbs on one row of its segment; on the final row, limb by limb,
//! `ACC_OUT + FEE + c_in = ACC_IN + c_out·2^26` with signed carries of
//! `Shape::carry_bits` bits. Every side stays below p (`layout` asserts it for
//! N = 8), so each limb equation holds over the integers and the sum telescopes to
//! the exact u128 identity.
//!
//! An output's `hidden = C(owner, blinding)` is a free witness: hashing it here
//! would add no soundness. A `hidden` with no known preimage only makes a note
//! nobody can spend, as a random owner always could.

mod air;
mod input_note;
mod layout;
mod output_note;
mod prove;
mod prove_error;
mod raw;
mod row_in;
mod row_out;
mod row_output;
mod selectors;
mod shape;
mod statement_error;
mod trace;
mod transfer_public;
mod transfer_witness;
mod verifier;
mod verify;
mod verify_error;
mod verify_with;
mod witness_error;

pub use air::TransferAir;
pub use input_note::InputNote;
pub use layout::*;
pub use output_note::OutputNote;
pub use prove::prove;
pub use prove_error::ProveError;
pub use raw::RawTransfer;
pub use row_in::row_in;
pub use row_out::row_out;
pub use row_output::row_output;
pub use shape::Shape;
pub use statement_error::StatementError;
pub use transfer_public::TransferPublic;
pub use transfer_witness::TransferWitness;
pub use verifier::Verifier;
pub use verify::verify;
pub use verify_error::VerifyError;
pub use witness_error::WitnessError;
