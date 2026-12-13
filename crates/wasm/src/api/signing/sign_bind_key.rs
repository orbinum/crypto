//! `sign_bind_key`: the account key's proof that its holder binds it to `target`, the
//! signature over `genesis_hash ‖ target` under `BIND_KEY_CONTEXT`. Both are 32 bytes in
//! hex. `randomness`: 32 fresh random bytes.

use orbinum_keys::signing::BIND_KEY_CONTEXT;

use crate::api::encoding::{bytes32, randomness};
use crate::api::error::{Error, Result};
use crate::api::keys::root;

pub fn sign_bind_key(
    root_bytes: &[u8],
    account: u32,
    genesis_hash: &str,
    target: &str,
    rnd: &[u8],
) -> Result<String> {
    let mut message = [0u8; 64];
    message[..32].copy_from_slice(&bytes32(genesis_hash, "genesis hash")?);
    message[32..].copy_from_slice(&bytes32(target, "account")?);
    let sig = root(root_bytes)?
        .signing_key(account)
        .sign(BIND_KEY_CONTEXT, &message, randomness(rnd)?)
        .ok_or_else(|| Error("sign: context too long".into()))?;
    Ok(hex::encode(sig))
}
