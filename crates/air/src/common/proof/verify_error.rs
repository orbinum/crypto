//! `VerifyError`: the statement was refused, the proof is over `max` bytes, does
//! not decode or has trailing bytes, has another height, or does not verify.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyError<S> {
    Statement(S),
    TooLarge,
    Malformed,
    WrongHeight,
    Invalid,
}
