//! Unit tests of `transfer`.
//!
//! ```text
//! shape                     2 → 2, 4 → 4 or 8 → 8, any other count refused, in a witness or a statement
//! each                      the first refusal of a list is the one reported
//! transfer_witness_json     each witness field refused by name, the shape checked first
//! transfer_statement_json   the statement of the AIR's, its JSON, and its fields refused by name
//! prove_transfer            a witness that is not JSON or does not conserve value
//! verify_transfer           a statement that is not JSON, and a proof that is not one
//! ```

mod each;
mod prove_transfer;
mod shape;
mod transfer_statement_json;
mod transfer_witness_json;
mod verify_transfer;
