//! `WitnessError`: why `UnshieldWitness` refused a witness: amounts that do not
//! conserve the note's value, an asset id or a call index that is not a canonical
//! field element, or a Merkle path of the wrong length.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessError {
    ValueNotConserved,
    AssetOutOfRange,
    WrongPathLength,
    CallIndexOutOfRange,
}
