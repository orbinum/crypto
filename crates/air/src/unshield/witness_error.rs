//! `WitnessError`: why `UnshieldWitness` refused a witness: amounts that do not
//! conserve the note's value, an asset id, a tree index or a call index that is not a
//! canonical field element, or a Merkle path of the wrong length. A `StatementError` maps to
//! the variant of the same name; a change commitment of all zeros, which only a
//! Poseidon preimage of zero could give, to `ValueNotConserved`.

use super::statement_error::StatementError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessError {
    ValueNotConserved,
    AssetOutOfRange,
    TreeOutOfRange,
    WrongPathLength,
    CallIndexOutOfRange,
}

impl From<StatementError> for WitnessError {
    fn from(e: StatementError) -> Self {
        match e {
            StatementError::AssetOutOfRange => Self::AssetOutOfRange,
            StatementError::TreeOutOfRange => Self::TreeOutOfRange,
            StatementError::ZeroChangeCommitment => Self::ValueNotConserved,
        }
    }
}
