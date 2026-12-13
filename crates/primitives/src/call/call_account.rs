//! `call_account`: the EVM address of a call digest, its first 20 bytes. No
//! secp256k1 key controls it.
//!
//! `ACCOUNT_BYTES`: the length of an EVM address, 20.

use crate::digest::{digest_to_bytes, Digest};

pub const ACCOUNT_BYTES: usize = 20;

pub fn call_account(call: &Digest) -> [u8; ACCOUNT_BYTES] {
    let bytes = digest_to_bytes(call);
    let mut out = [0u8; ACCOUNT_BYTES];
    out.copy_from_slice(&bytes[..ACCOUNT_BYTES]);
    out
}
