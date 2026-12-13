//! `StatementError`: why `TransferPublic::public_values` refused a statement: no
//! shape (`WrongShape`), a non-canonical asset id (`AssetOutOfRange`), no real
//! input (`NoRealInput`), a dummy whose root is not the first real input's
//! (`DummyRoot`), or two equal real nullifiers (`SameNoteTwice`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatementError {
    WrongShape,
    AssetOutOfRange,
    NoRealInput,
    DummyRoot,
    SameNoteTwice,
}
