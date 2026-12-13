//! `verify_extrinsic`: whether `signature` (hex) is the key's signature over
//! `signer ‖ payload` under `EXTRINSIC_CONTEXT`, as the runtime checks it.

use orbinum_keys::signing::{EXTRINSIC_CONTEXT, SIGNATURE_BYTES};

use super::public_key::public_key;
use super::signed_message::signed_message;
use crate::api::encoding::bytes;
use crate::api::error::Result;

pub fn verify_extrinsic(
    public_key_hex: &str,
    signer: &str,
    payload: &[u8],
    signature: &str,
) -> Result<bool> {
    let sig: [u8; SIGNATURE_BYTES] = bytes(signature, "signature")?;
    let message = signed_message(signer, payload)?;
    Ok(public_key(public_key_hex)?.verify(EXTRINSIC_CONTEXT, &message, &sig))
}
