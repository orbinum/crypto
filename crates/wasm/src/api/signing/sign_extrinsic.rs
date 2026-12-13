//! `sign_extrinsic`: the account key's signature over `signer ‖ payload` under
//! `EXTRINSIC_CONTEXT`. `signer` is the 32-byte account the extrinsic is signed for, in
//! hex: naming it keeps a signature for one account from being replayed for another
//! bound to the same key. `payload` is the signing payload as the runtime's `Verify`
//! receives it (its blake2_256 when longer than 256 bytes). `randomness`: 32 fresh
//! random bytes.

use orbinum_keys::signing::EXTRINSIC_CONTEXT;

use super::signed_message::signed_message;
use crate::api::encoding::randomness;
use crate::api::error::{Error, Result};
use crate::api::keys::root;

pub fn sign_extrinsic(
    root_bytes: &[u8],
    account: u32,
    signer: &str,
    payload: &[u8],
    rnd: &[u8],
) -> Result<String> {
    let message = signed_message(signer, payload)?;
    let sig = root(root_bytes)?
        .signing_key(account)
        .sign(EXTRINSIC_CONTEXT, &message, randomness(rnd)?)
        .ok_or_else(|| Error("sign: context too long".into()))?;
    Ok(hex::encode(sig))
}
