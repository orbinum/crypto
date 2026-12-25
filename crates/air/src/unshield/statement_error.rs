//! `StatementError`: why `UnshieldPublic::public_values` refused a statement: an
//! asset id or a tree index that is not a canonical field element (`AssetOutOfRange`,
//! `TreeOutOfRange`), or a change commitment of all zeros (`ZeroChangeCommitment`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatementError {
    AssetOutOfRange,
    TreeOutOfRange,
    ZeroChangeCommitment,
}
