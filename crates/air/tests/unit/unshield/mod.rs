//! Unit tests of `unshield`.
//!
//! ```text
//! kind               each statement's name, public values and selectors
//! row_in             the row a permutation reads its input on
//! row_out            the row a permutation gives its output on
//! air                padding, 132 proven bits for both kinds, the declared degree
//! unshield_public    the statement's refusals and its public values
//! unshield_witness   the witness's refusals, its carries and its statement
//! witness_error      a statement error as the witness error of its name
//! raw                the field form's commitments and public values
//! trace              the trace's permutations against the native hash, its registers
//! row_output         a permutation's output in an unshield trace
//! prove              the witnesses `prove` refuses before any proof
//! verify             the statements and encodings `verify` refuses before the STARK
//! verifier           the same refusals through a kept `Verifier`
//! ```

mod air;
mod kind;
mod prove;
mod raw;
mod row_in;
mod row_out;
mod row_output;
mod trace;
mod unshield_public;
mod unshield_witness;
mod verifier;
mod verify;
mod witness_error;
