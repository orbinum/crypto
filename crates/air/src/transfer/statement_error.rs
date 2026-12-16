//! `StatementError`: why `TransferPublic::public_values` refused a statement: no
//! shape (`WrongShape`), a non-canonical asset id (`AssetOutOfRange`), or two equal
//! nullifiers (`SameNoteTwice`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatementError {
    WrongShape,
    AssetOutOfRange,
    SameNoteTwice,
}
