//! A transfer across the boundary: the witness the wallet sends, the statement it
//! gets back (and the runtime checks), and `prove`/`verify`. Inputs and outputs are
//! lists of the same length, 2, 4 or 8 (the shape); the wallet pads with value-0
//! notes. A statement names its AIR in `air`, which must be its shape's, and one
//! for another AIR is refused.
//!
//! ```text
//! input_note_json           InputNoteJson: a note the transfer spends
//! output_note_json          OutputNoteJson: a note the transfer creates
//! transfer_witness_json     TransferWitnessJson: the witness, and its parsing
//! transfer_statement_json   TransferStatementJson: the statement, from and to the AIR's
//! shape                     the shape of `inputs → outputs`
//! each                      a fallible conversion over a list
//! prove_transfer            the statement and proof of a witness
//! verify_transfer           a proof checked against its statement
//! ```

mod each;
mod input_note_json;
mod output_note_json;
mod prove_transfer;
mod shape;
mod transfer_statement_json;
mod transfer_witness_json;
mod verify_transfer;

pub use input_note_json::InputNoteJson;
pub use output_note_json::OutputNoteJson;
pub use prove_transfer::prove_transfer;
pub use transfer_statement_json::TransferStatementJson;
pub use transfer_witness_json::TransferWitnessJson;
pub use verify_transfer::verify_transfer;
