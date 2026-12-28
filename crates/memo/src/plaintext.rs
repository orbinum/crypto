//! `NotePlaintext`: the 68 bytes a note's memo carries: `value u128 LE ‖ asset u32 LE ‖
//! blinding`, the blinding a 48-byte digest.
//! The owner does not travel: it is the recipient's own. `decode` refuses an asset or a
//! blinding that is not a canonical field element, since no note could hold it. Its
//! `Debug` shows none of its fields: they are what the memo hides. It is a `Copy` value,
//! so it is not wiped: a caller that holds it decides how long it lives.
//!
//! `commitment`: the note's commitment to `owner`, as the 48 bytes every key that seals
//! it is bound to (`kdf::note_key`): `orbinum_primitives::note::commitment` of its
//! value, asset and blinding. `None` for a note no leaf could hold. The sealers compute
//! it themselves, so a memo is always bound to the commitment the chain holds for its
//! note.

use orbinum_primitives::{
    digest_from_bytes, digest_to_bytes, note, Digest, Hasher, DIGEST_BYTES, F,
};
use p3_field::PrimeField32;

use crate::layout::PLAINTEXT_LEN;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NotePlaintext {
    pub value: u128,
    pub asset: u32,
    pub blinding: [u8; DIGEST_BYTES],
}

impl core::fmt::Debug for NotePlaintext {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("NotePlaintext { .. }")
    }
}

impl NotePlaintext {
    pub fn encode(&self) -> [u8; PLAINTEXT_LEN] {
        let mut out = [0u8; PLAINTEXT_LEN];
        out[..16].copy_from_slice(&self.value.to_le_bytes());
        out[16..20].copy_from_slice(&self.asset.to_le_bytes());
        out[20..].copy_from_slice(&self.blinding);
        out
    }

    pub fn decode(bytes: &[u8; PLAINTEXT_LEN]) -> Option<Self> {
        let note = Self {
            value: u128::from_le_bytes(bytes[..16].try_into().ok()?),
            asset: u32::from_le_bytes(bytes[16..20].try_into().ok()?),
            blinding: bytes[20..].try_into().ok()?,
        };
        note.is_valid().then_some(note)
    }

    pub fn is_valid(&self) -> bool {
        self.asset < F::ORDER_U32 && digest_from_bytes(&self.blinding).is_ok()
    }

    pub fn commitment(&self, h: &Hasher, owner: &Digest) -> Option<[u8; DIGEST_BYTES]> {
        let blinding = digest_from_bytes(&self.blinding).ok()?;
        let cm = note::commitment(h, self.value, self.asset, owner, &blinding).ok()?;
        Some(digest_to_bytes(&cm))
    }
}
