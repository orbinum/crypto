//! Why a protocol input was refused: a 32-bit word at or above the modulus
//! (`NonCanonicalElement`), an asset id that is not a canonical field element
//! (`AssetOutOfRange`), a Merkle path without `TREE_DEPTH` levels
//! (`WrongPathLength`), a call index that is not a canonical field element
//! (`CallIndexOutOfRange`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NonCanonicalElement,
    AssetOutOfRange,
    WrongPathLength,
    CallIndexOutOfRange,
}
