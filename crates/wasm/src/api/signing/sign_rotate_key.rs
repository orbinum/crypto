//! `sign_rotate_key`: the bound account key's consent to its replacement by
//! `new_public_key`, the signature over `genesis_hash ‖ target ‖ nonce ‖ new_public_key`
//! under `ROTATE_KEY_CONTEXT`. `genesis_hash` and `target` are 32 bytes in hex,
//! `new_public_key` the 1312 bytes of an ML-DSA-44 key in hex, `nonce` the nonce of the
//! extrinsic that rotates, little-endian. `randomness`: 32 fresh random bytes.

use orbinum_keys::signing::ROTATE_KEY_CONTEXT;

use super::public_key::public_key;
use crate::api::encoding::{bytes32, randomness};
use crate::api::error::{Error, Result};
use crate::api::keys::root;

pub fn sign_rotate_key(
    root_bytes: &[u8],
    account: u32,
    genesis_hash: &str,
    target: &str,
    nonce: u32,
    new_public_key: &str,
    rnd: &[u8],
) -> Result<String> {
    let new_key = public_key(new_public_key)?;
    let mut message = Vec::with_capacity(68 + new_key.as_bytes().len());
    message.extend_from_slice(&bytes32(genesis_hash, "genesis hash")?);
    message.extend_from_slice(&bytes32(target, "account")?);
    message.extend_from_slice(&nonce.to_le_bytes());
    message.extend_from_slice(new_key.as_bytes());
    let sig = root(root_bytes)?
        .signing_key(account)
        .sign(ROTATE_KEY_CONTEXT, &message, randomness(rnd)?)
        .ok_or_else(|| Error("sign: context too long".into()))?;
    Ok(hex::encode(sig))
}
