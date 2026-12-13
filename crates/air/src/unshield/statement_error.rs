//! `StatementError`: why `UnshieldPublic::public_values` refused a statement: an
//! asset id that is not a canonical field element (`AssetOutOfRange`), or a change
//! commitment of all zeros (`ZeroChangeCommitment`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatementError {
    AssetOutOfRange,
    ZeroChangeCommitment,
}
