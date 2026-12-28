//! Unit tests of `transfer`.
//!
//! ```text
//! shape              the three shapes, their columns, public values and segments
//! row_in             the row a permutation reads its input on
//! row_out            the row a permutation gives its output on
//! selectors          the periodic selectors each shape adds
//! air                the declared degree, 132 proven bits, every cell bound or unread
//! transfer_public    the statement's refusals and its public values
//! transfer_witness   the witness's refusals, its carries and its statement
//! witness_error      a statement error as the witness error of its name
//! raw                the field form's commitments and public values, dummies included
//! trace              the trace's permutations against the native hash, its accumulators
//! row_output         a permutation's output in a transfer trace
//! prove              the witnesses `prove` refuses before any proof
//! verify_with        the order of the checks before the STARK (through `verify`)
//! verify             the statements and encodings `verify` refuses before the STARK
//! verifier           the same refusals through a kept `Verifier`
//! ```

mod air;
mod prove;
mod raw;
mod row_in;
mod row_out;
mod row_output;
mod selectors;
mod shape;
mod trace;
mod transfer_public;
mod transfer_witness;
mod verifier;
mod verify;
mod verify_with;
mod witness_error;
