//! `expand`, seen through `SecretKey::public_key`: `SHAKE256(seed, 96 bytes)` gives
//! ML-KEM-768's `d ‖ z` (64 bytes) and the X25519 secret (32 bytes), so the public key
//! is the ML-KEM encapsulation key of the first part followed by the X25519 public key
//! of the second, and any change to the seed reaches both halves.
//!
//! `shake96`: the 96 bytes `expand` reads from a seed.

use ml_kem::array::Array;
use ml_kem::{KeyExport, MlKem768};
use orbinum_keys::xwing::{SecretKey, PUBLIC_KEY_BYTES};
use shake::{ExtendableOutput, Shake256, Update, XofReader};
use x25519_dalek::{PublicKey, StaticSecret};

const PK_M: usize = 1184;

fn shake96(seed: &[u8; 32]) -> [u8; 96] {
    let mut buf = [0u8; 96];
    let mut xof = Shake256::default();
    xof.update(seed);
    xof.finalize_xof().read(&mut buf);
    buf
}

#[test]
fn the_public_key_is_the_expanded_ml_kem_key_then_the_x25519_key() {
    for seed in [[0u8; 32], [1; 32], [0xa5; 32]] {
        let buf = shake96(&seed);
        let mut d = Array::default();
        d.copy_from_slice(&buf[..64]);
        let dk_m = ml_kem::DecapsulationKey::<MlKem768>::from_seed(d);
        let sk_x = StaticSecret::from(<[u8; 32]>::try_from(&buf[64..]).unwrap());
        let pk = SecretKey::from_seed(seed).public_key();
        assert_eq!(pk.as_bytes().len(), PUBLIC_KEY_BYTES);
        assert_eq!(
            &pk.as_bytes()[..PK_M],
            dk_m.encapsulation_key().to_bytes().as_slice()
        );
        assert_eq!(&pk.as_bytes()[PK_M..], PublicKey::from(&sk_x).as_bytes());
    }
}

#[test]
fn every_seed_byte_reaches_both_halves_of_the_key() {
    let base = *SecretKey::from_seed([0x11; 32]).public_key().as_bytes();
    for i in 0..32 {
        let mut seed = [0x11; 32];
        seed[i] ^= 0x80;
        let pk = *SecretKey::from_seed(seed).public_key().as_bytes();
        assert_ne!(pk[..PK_M], base[..PK_M], "byte {i}: ML-KEM part");
        assert_ne!(pk[PK_M..], base[PK_M..], "byte {i}: X25519 part");
    }
}
