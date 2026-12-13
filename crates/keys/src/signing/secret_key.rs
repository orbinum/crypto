//! `SecretKey`: an ML-DSA-44 signing key, its 32-byte seed ξ (`KeyGen_internal`);
//! everything else is expanded from it on use, and zeroed when dropped, as the seed is.
//! It is not `Clone`: no copy of the seed outlives the one key.
//!
//! `sign`: `ML-DSA.Sign` (FIPS 204, Algorithm 2) with `randomness` as `rnd`: the
//! hedged variant when it is fresh random bytes, the deterministic one when it is
//! zero. A context longer than 255 bytes is refused (`None`).

use ml_dsa::{ExpandedSigningKey, MlDsa44, Seed, B32};
use zeroize::{Zeroize, ZeroizeOnDrop};

use super::public_key::PublicKey1312;
use super::sizes::{PUBLIC_KEY_BYTES, RANDOMNESS_BYTES, SEED_BYTES, SIGNATURE_BYTES};

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SecretKey([u8; SEED_BYTES]);

impl SecretKey {
    pub fn from_seed(seed: [u8; SEED_BYTES]) -> Self {
        Self(seed)
    }

    fn expanded(&self) -> ExpandedSigningKey<MlDsa44> {
        let mut seed = Seed::from(self.0);
        let sk = ExpandedSigningKey::<MlDsa44>::from_seed(&seed);
        seed.zeroize();
        sk
    }

    pub fn public_key(&self) -> PublicKey1312 {
        let enc = self.expanded().verifying_key().encode();
        let mut bytes = [0u8; PUBLIC_KEY_BYTES];
        bytes.copy_from_slice(enc.as_slice());
        PublicKey1312::from_bytes(&bytes)
    }

    pub fn sign(
        &self,
        context: &[u8],
        message: &[u8],
        randomness: &[u8; RANDOMNESS_BYTES],
    ) -> Option<[u8; SIGNATURE_BYTES]> {
        let ctx_len = u8::try_from(context.len()).ok()?;
        let rnd = B32::from(*randomness);
        let sig = self
            .expanded()
            .sign_internal(&[&[0, ctx_len], context, message], &rnd);
        let mut out = [0u8; SIGNATURE_BYTES];
        out.copy_from_slice(sig.encode().as_slice());
        Some(out)
    }
}
