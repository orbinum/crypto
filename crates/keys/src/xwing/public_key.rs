//! `PublicKey1216`: an encapsulation key, checked on construction (FIPS 203 §7.2 on
//! the ML-KEM part; `InvalidPublicKey` otherwise).
//!
//! `from_trusted`: a key `SecretKey::public_key` just built, which needs no check.
//!
//! `encapsulate` is `EncapsulateDerand`: `eseed` is ML-KEM's message ‖ the X25519
//! ephemeral secret. It must be uniformly random, or derived from a secret the
//! sender never reuses for another encapsulation.

use ml_kem::array::Array;
use ml_kem::MlKem768;
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroize;

use super::combine::combine;
use super::invalid_public_key::InvalidPublicKey;
use super::sizes::{
    CIPHERTEXT_BYTES, CT_M, ENCAPSULATION_SEED_BYTES, PK_M, PUBLIC_KEY_BYTES, SHARED_SECRET_BYTES,
};

type EkM = ml_kem::EncapsulationKey<MlKem768>;

#[derive(Clone, PartialEq, Eq)]
pub struct PublicKey1216 {
    bytes: [u8; PUBLIC_KEY_BYTES],
}

impl PublicKey1216 {
    pub fn from_bytes(bytes: &[u8; PUBLIC_KEY_BYTES]) -> Result<Self, InvalidPublicKey> {
        ek_m(bytes)?;
        Ok(Self { bytes: *bytes })
    }

    pub(super) fn from_trusted(bytes: [u8; PUBLIC_KEY_BYTES]) -> Self {
        Self { bytes }
    }

    pub fn as_bytes(&self) -> &[u8; PUBLIC_KEY_BYTES] {
        &self.bytes
    }

    pub fn encapsulate(
        &self,
        eseed: &[u8; ENCAPSULATION_SEED_BYTES],
    ) -> ([u8; CIPHERTEXT_BYTES], [u8; SHARED_SECRET_BYTES]) {
        let ek_m = ek_m(&self.bytes).expect("checked on construction");
        let pk_x = PublicKey::from(<[u8; 32]>::try_from(&self.bytes[PK_M..]).unwrap());
        let ek_x = StaticSecret::from(<[u8; 32]>::try_from(&eseed[32..]).unwrap());
        let ct_x = PublicKey::from(&ek_x);
        let ss_x = ek_x.diffie_hellman(&pk_x);
        let mut m = Array::default();
        m.copy_from_slice(&eseed[..32]);
        let (ct_m, mut ss_m) = ek_m.encapsulate_deterministic(&m);
        m.zeroize();
        let mut ct = [0u8; CIPHERTEXT_BYTES];
        ct[..CT_M].copy_from_slice(ct_m.as_slice());
        ct[CT_M..].copy_from_slice(ct_x.as_bytes());
        let ss = combine(
            ss_m.as_slice(),
            ss_x.as_bytes(),
            ct_x.as_bytes(),
            pk_x.as_bytes(),
        );
        ss_m.zeroize();
        (ct, ss)
    }
}

fn ek_m(bytes: &[u8; PUBLIC_KEY_BYTES]) -> Result<EkM, InvalidPublicKey> {
    let mut enc = ml_kem::Key::<EkM>::default();
    enc.copy_from_slice(&bytes[..PK_M]);
    EkM::new(&enc).map_err(|_| InvalidPublicKey)
}
