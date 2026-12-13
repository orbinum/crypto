//! `signed_message`: what an extrinsic signature covers, `signer ‖ payload`, with
//! `signer` the 32-byte account in hex. `payload` is what the runtime's `Verify`
//! receives: the signing payload, or its blake2_256 when longer than
//! `MAX_PAYLOAD_BYTES`, so anything longer is refused: it would never verify on chain,
//! and the key signs no arbitrary data.

use orbinum_keys::signing::MAX_PAYLOAD_BYTES;

use crate::api::encoding::bytes32;
use crate::api::error::{Error, Result};

pub fn signed_message(signer: &str, payload: &[u8]) -> Result<Vec<u8>> {
    if payload.len() > MAX_PAYLOAD_BYTES {
        return Err(Error(format!(
            "payload: at most {MAX_PAYLOAD_BYTES} bytes, got {}; sign its blake2_256",
            payload.len()
        )));
    }
    let mut message = bytes32(signer, "signer")?.to_vec();
    message.extend_from_slice(payload);
    Ok(message)
}
