//! `PublicKey1216`: `from_bytes` accepts every draft-11 key and keeps its bytes, and
//! refuses one whose ML-KEM part fails FIPS 203 §7.2 with `InvalidPublicKey`; the
//! X25519 part is not checked. `encapsulate` follows its seed: the draft's seeds give
//! its ciphertexts and secrets, the first 32 bytes reach only the ML-KEM ciphertext and
//! the last 32 only the X25519 one, and the sizes are the draft's.
//!
//! `rejects_a_public_key_that_fails_the_fips203_check`: the first 12-bit coefficient
//! set to 0xfff, above q = 3329. `a_refused_key_is_an_invalid_public_key`: the
//! last one (`T_HAT` bytes of coefficients precede the 32-byte seed ρ) set to 0xfff.

use orbinum_keys::xwing::{
    InvalidPublicKey, PublicKey1216, SecretKey, CIPHERTEXT_BYTES, ENCAPSULATION_SEED_BYTES,
    PUBLIC_KEY_BYTES, SECRET_KEY_BYTES, SHARED_SECRET_BYTES,
};

use crate::support::{join, VECTORS};

const PK_M: usize = 1184;
const CT_M: usize = 1088;
const T_HAT: usize = 1152;

#[test]
fn rejects_a_public_key_that_fails_the_fips203_check() {
    let mut bytes = *SecretKey::from_seed([1; 32]).public_key().as_bytes();
    bytes[0] = 0xff;
    bytes[1] |= 0x0f;
    assert!(PublicKey1216::from_bytes(&bytes).is_err());
}

#[test]
fn a_refused_key_is_an_invalid_public_key() {
    let mut bytes = *SecretKey::from_seed([2; 32]).public_key().as_bytes();
    bytes[T_HAT - 2] |= 0xf0;
    bytes[T_HAT - 1] = 0xff;
    assert_eq!(
        PublicKey1216::from_bytes(&bytes).err(),
        Some(InvalidPublicKey)
    );
}

#[test]
fn every_draft_11_key_is_accepted_and_kept_as_given() {
    for v in VECTORS.iter() {
        let bytes: [u8; PUBLIC_KEY_BYTES] = join(v.pk).try_into().unwrap();
        let pk = PublicKey1216::from_bytes(&bytes).expect("valid key");
        assert_eq!(pk.as_bytes(), &bytes);
    }
}

#[test]
fn only_the_ml_kem_part_is_checked() {
    let mut bytes = *SecretKey::from_seed([3; 32]).public_key().as_bytes();
    bytes[PK_M..].copy_from_slice(&[0xff; 32]);
    assert!(PublicKey1216::from_bytes(&bytes).is_ok());
}

#[test]
fn draft_11_encapsulation_seeds_give_their_ciphertexts() {
    for (i, v) in VECTORS.iter().enumerate() {
        let pk = PublicKey1216::from_bytes(&join(v.pk).try_into().unwrap()).unwrap();
        let eseed: [u8; ENCAPSULATION_SEED_BYTES] = join(v.eseed).try_into().unwrap();
        let (ct, ss) = pk.encapsulate(&eseed);
        assert_eq!(ct.to_vec(), join(v.ct), "vector {i}");
        assert_eq!(hex::encode(ss), v.ss, "vector {i}");
    }
}

#[test]
fn each_half_of_the_seed_reaches_its_half_of_the_ciphertext() {
    let pk = SecretKey::from_seed([4; 32]).public_key();
    let eseed = [0x21; ENCAPSULATION_SEED_BYTES];
    let (ct, ss) = pk.encapsulate(&eseed);
    assert_eq!(pk.encapsulate(&eseed), (ct, ss));

    let mut m = eseed;
    m[0] ^= 1;
    let (ct_m, ss_m) = pk.encapsulate(&m);
    assert_ne!(ct_m[..CT_M], ct[..CT_M]);
    assert_eq!(ct_m[CT_M..], ct[CT_M..]);
    assert_ne!(ss_m, ss);

    let mut x = eseed;
    x[40] ^= 1;
    let (ct_x, ss_x) = pk.encapsulate(&x);
    assert_eq!(ct_x[..CT_M], ct[..CT_M]);
    assert_ne!(ct_x[CT_M..], ct[CT_M..]);
    assert_ne!(ss_x, ss);
}

#[test]
fn the_sizes_are_the_draft_s() {
    assert_eq!(SECRET_KEY_BYTES, 32);
    assert_eq!(PUBLIC_KEY_BYTES, PK_M + 32);
    assert_eq!(CIPHERTEXT_BYTES, CT_M + 32);
    assert_eq!(SHARED_SECRET_BYTES, 32);
    assert_eq!(ENCAPSULATION_SEED_BYTES, 64);
}
