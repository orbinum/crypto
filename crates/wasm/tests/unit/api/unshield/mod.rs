//! Unit tests of `unshield`.
//!
//! ```text
//! unshield_witness_json     the wallet's JSON, `callIndex` optional, each field refused by name
//! unshield_statement_json   the statement of the AIR's, its JSON, and its fields refused by name
//! prove_unshield            bad encodings and a witness that does not conserve value
//! verify_unshield           a statement that is not JSON, and a proof that is not one
//! ```

mod prove_unshield;
mod unshield_statement_json;
mod unshield_witness_json;
mod verify_unshield;
