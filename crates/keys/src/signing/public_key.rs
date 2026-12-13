//! `PublicKey1312`: an ML-DSA-44 verifying key. Every 1312 bytes decode to one
//! (FIPS 204 `pkDecode`), so construction checks nothing.
//!
//! `verify`: `ML-DSA.Verify(pk, message, signature, context)`. A context longer than
//! 255 bytes, or a signature whose hint does not decode, never verifies.
//!
//! `address` and `account_id`: the EVM address and the account this key signs for when
//! no other key is bound to it.

use ml_dsa::{EncodedVerifyingKey, MlDsa44, Signature, VerifyingKey};

use super::account_id::account_id;
use super::address::address;
use super::scheme::ML_DSA_44;
use super::sizes::{ACCOUNT_ID_BYTES, ADDRESS_BYTES, PUBLIC_KEY_BYTES, SIGNATURE_BYTES};

#[derive(Clone, PartialEq, Eq)]
pub struct PublicKey1312 {
    bytes: [u8; PUBLIC_KEY_BYTES],
}

impl PublicKey1312 {
    pub fn from_bytes(bytes: &[u8; PUBLIC_KEY_BYTES]) -> Self {
        Self { bytes: *bytes }
    }

    pub fn as_bytes(&self) -> &[u8; PUBLIC_KEY_BYTES] {
        &self.bytes
    }

    pub fn address(&self) -> [u8; ADDRESS_BYTES] {
        address(ML_DSA_44, &self.bytes)
    }

    pub fn account_id(&self) -> [u8; ACCOUNT_ID_BYTES] {
        account_id(ML_DSA_44, &self.bytes)
    }

    pub fn verify(
        &self,
        context: &[u8],
        message: &[u8],
        signature: &[u8; SIGNATURE_BYTES],
    ) -> bool {
        let Ok(sig) = Signature::<MlDsa44>::try_from(&signature[..]) else {
            return false;
        };
        let enc = EncodedVerifyingKey::<MlDsa44>::from(self.bytes);
        VerifyingKey::<MlDsa44>::decode(&enc).verify_with_context(message, context, &sig)
    }
}
