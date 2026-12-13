//! `public_key`: an ML-DSA-44 public key from the hex of its 1312 bytes.

use orbinum_keys::signing::{PublicKey1312, PUBLIC_KEY_BYTES};

use crate::api::encoding::bytes;
use crate::api::error::Result;

pub fn public_key(hex: &str) -> Result<PublicKey1312> {
    let b: [u8; PUBLIC_KEY_BYTES] = bytes(hex, "public key")?;
    Ok(PublicKey1312::from_bytes(&b))
}
