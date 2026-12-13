//! The ML-DSA context string of each kind of message an account key signs, so a
//! signature given for one kind never verifies as another.
//!
//! `EXTRINSIC_CONTEXT`: `account ‖ payload`, the account an extrinsic is signed for
//! and its signing payload as `Verify` receives it.
//!
//! `BIND_KEY_CONTEXT`: the proof that the key's holder binds it to an account
//! (`genesis_hash ‖ account`).

pub const EXTRINSIC_CONTEXT: &[u8] = b"orbinum/v1/extrinsic";
pub const BIND_KEY_CONTEXT: &[u8] = b"orbinum/v1/bind-key";
