//! An unshield across the boundary: the witness the wallet sends, the statement
//! it gets back (and the runtime checks), and `prove`/`verify`. A statement names
//! its AIR in `air`, and one for another AIR is refused. `callIndex` makes the
//! spend a call spend into call account `callIndex` of `sk`, and the statement
//! then carries its `call` digest and the call AIR's id.
//!
//! ```text
//! unshield_witness_json     UnshieldWitnessJson: the witness, and its parsing
//! unshield_statement_json   UnshieldStatementJson: the statement, from and to the AIR's
//! prove_unshield            the statement and proof of a witness
//! verify_unshield           a proof checked against its statement
//! ```

mod prove_unshield;
mod unshield_statement_json;
mod unshield_witness_json;
mod verify_unshield;

pub use prove_unshield::prove_unshield;
pub use unshield_statement_json::UnshieldStatementJson;
pub use unshield_witness_json::UnshieldWitnessJson;
pub use verify_unshield::verify_unshield;
