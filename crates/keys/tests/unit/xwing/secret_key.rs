//! `SecretKey`: a seed is its key, deterministically; the draft-11 seeds give the
//! draft's public keys and open its ciphertexts; decapsulation inverts encapsulation,
//! and another key opens another secret.
//!
//! `tampered_ciphertext_gives_another_secret`: a flipped bit in the ML-KEM part is
//! ML-KEM's implicit rejection; one in the X25519 part is bound by the combiner.

use orbinum_keys::xwing::{PublicKey1216, SecretKey, CIPHERTEXT_BYTES};

use crate::support::{join, VECTORS};

#[test]
fn tampered_ciphertext_gives_another_secret() {
    let sk = SecretKey::from_seed([7; 32]);
    let (mut ct, ss) = sk.public_key().encapsulate(&[9; 64]);
    ct[0] ^= 1;
    assert_ne!(sk.decapsulate(&ct), ss, "ML-KEM implicit rejection");
    ct[0] ^= 1;
    ct[1119] ^= 1;
    assert_ne!(
        sk.decapsulate(&ct),
        ss,
        "the X25519 part is bound by the combiner"
    );
}

#[test]
fn draft_11_seeds_give_their_keys_and_open_their_ciphertexts() {
    for (i, v) in VECTORS.iter().enumerate() {
        let sk = SecretKey::from_seed(hex::decode(v.seed).unwrap().try_into().unwrap());
        assert_eq!(
            sk.public_key().as_bytes().to_vec(),
            join(v.pk),
            "vector {i}"
        );
        let ct: [u8; CIPHERTEXT_BYTES] = join(v.ct).try_into().unwrap();
        assert_eq!(hex::encode(sk.decapsulate(&ct)), v.ss, "vector {i}");
    }
}

#[test]
fn a_seed_is_its_key() {
    let sk = SecretKey::from_seed([0x40; 32]);
    assert!(sk.public_key() == SecretKey::from_seed([0x40; 32]).public_key());
    assert!(sk.clone().public_key() == sk.public_key());
    assert!(sk.public_key() != SecretKey::from_seed([0x41; 32]).public_key());
}

#[test]
fn decapsulation_inverts_encapsulation() {
    for seed in [[0u8; 32], [0x13; 32], [0xff; 32]] {
        let sk = SecretKey::from_seed(seed);
        let pk = sk.public_key();
        for eseed in [[0u8; 64], [0x77; 64], [0xff; 64]] {
            let (ct, ss) = pk.encapsulate(&eseed);
            assert_eq!(sk.decapsulate(&ct), ss);
        }
    }
}

#[test]
fn another_key_opens_another_secret() {
    let alice = SecretKey::from_seed([0x0a; 32]);
    let bob = SecretKey::from_seed([0x0b; 32]);
    let pk: PublicKey1216 = alice.public_key();
    let (ct, ss) = pk.encapsulate(&[0x5c; 64]);
    assert_ne!(bob.decapsulate(&ct), ss);
}
