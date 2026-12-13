//! `SecretKey`: a decapsulation key, a 32-byte seed, everything else expanded from it.
//!
//! `from_seed` is `GenerateKeyPairDerand`: the seed must be uniformly random, or
//! derived from one (`derive`).

use ml_kem::{Decapsulate, KeyExport, MlKem768};
use x25519_dalek::PublicKey;
use zeroize::{Zeroize, ZeroizeOnDrop};

use super::combine::combine;
use super::expand::expand;
use super::public_key::PublicKey1216;
use super::sizes::{
    CIPHERTEXT_BYTES, CT_M, PK_M, PUBLIC_KEY_BYTES, SECRET_KEY_BYTES, SHARED_SECRET_BYTES,
};

#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SecretKey([u8; SECRET_KEY_BYTES]);

impl SecretKey {
    pub fn from_seed(seed: [u8; SECRET_KEY_BYTES]) -> Self {
        Self(seed)
    }

    pub fn public_key(&self) -> PublicKey1216 {
        let e = expand(&self.0);
        let mut bytes = [0u8; PUBLIC_KEY_BYTES];
        bytes[..PK_M].copy_from_slice(e.dk_m.encapsulation_key().to_bytes().as_slice());
        bytes[PK_M..].copy_from_slice(e.pk_x.as_bytes());
        PublicKey1216::from_trusted(bytes)
    }

    pub fn decapsulate(&self, ct: &[u8; CIPHERTEXT_BYTES]) -> [u8; SHARED_SECRET_BYTES] {
        let e = expand(&self.0);
        let mut ct_m = ml_kem::Ciphertext::<MlKem768>::default();
        ct_m.copy_from_slice(&ct[..CT_M]);
        let ct_x: [u8; 32] = ct[CT_M..].try_into().unwrap();
        let mut ss_m = e.dk_m.decapsulate(&ct_m);
        let ss_x = e.sk_x.diffie_hellman(&PublicKey::from(ct_x));
        let ss = combine(ss_m.as_slice(), ss_x.as_bytes(), &ct_x, e.pk_x.as_bytes());
        ss_m.zeroize();
        ss
    }
}
