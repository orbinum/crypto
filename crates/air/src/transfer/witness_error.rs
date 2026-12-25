//! `WitnessError`: why `TransferWitness` refused a witness: no shape or inputs and
//! outputs of different counts (`WrongShape`), sums that differ or overflow u128
//! (`ValueNotConserved`), a non-canonical asset id or tree index (`AssetOutOfRange`,
//! `TreeOutOfRange`), a Merkle path of the wrong length (`WrongPathLength`), no real input (`NoRealInput`), or
//! two inputs with one nullifier (`SameNoteTwice`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessError {
    WrongShape,
    ValueNotConserved,
    AssetOutOfRange,
    TreeOutOfRange,
    WrongPathLength,
    NoRealInput,
    SameNoteTwice,
}
