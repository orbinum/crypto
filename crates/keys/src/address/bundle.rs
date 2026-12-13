//! `Bundle`: what a sender needs to pay someone, an owner and an X-Wing key, and the
//! address that commits to it.
//!
//! `Bundle::from_bytes`: parses and validates (canonical owner, X-Wing key
//! passing FIPS 203 §7.2).
//!
//! `Bundle::address`: `SHA3-256(len(label) ‖ label ‖ bundle)`, the label
//! `orbinum/v1/address`.

use orbinum_primitives::{digest_from_bytes, digest_to_bytes, Digest, DIGEST_BYTES};
use sha3::{Digest as _, Sha3_256};

use super::error::AddressError;
use super::format::{BUNDLE_BYTES, VERSION};
use super::orbpq::Address;
use crate::xwing::PublicKey1216;

const KEM_AT: usize = 1 + DIGEST_BYTES;
const LABEL: &[u8] = b"orbinum/v1/address";

#[derive(Clone, PartialEq, Eq)]
pub struct Bundle {
    pub owner: Digest,
    pub kem: PublicKey1216,
}

impl Bundle {
    pub fn to_bytes(&self) -> [u8; BUNDLE_BYTES] {
        let mut out = [0u8; BUNDLE_BYTES];
        out[0] = VERSION;
        out[1..KEM_AT].copy_from_slice(&digest_to_bytes(&self.owner));
        out[KEM_AT..].copy_from_slice(self.kem.as_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, AddressError> {
        let bytes: &[u8; BUNDLE_BYTES] = bytes.try_into().map_err(|_| AddressError::WrongLength)?;
        if bytes[0] != VERSION {
            return Err(AddressError::UnknownVersion);
        }
        let owner = digest_from_bytes(bytes[1..KEM_AT].try_into().unwrap())
            .map_err(|_| AddressError::NonCanonicalOwner)?;
        let kem = PublicKey1216::from_bytes(bytes[KEM_AT..].try_into().unwrap())
            .map_err(|_| AddressError::InvalidKemKey)?;
        Ok(Self { owner, kem })
    }

    pub fn address(&self) -> Address {
        let mut h = Sha3_256::new();
        h.update([LABEL.len() as u8]);
        h.update(LABEL);
        h.update(self.to_bytes());
        Address(h.finalize().into())
    }
}
