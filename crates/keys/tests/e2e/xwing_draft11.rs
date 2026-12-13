//! The test vectors of `draft-connolly-cfrg-xwing-kem-11`, Appendix C
//! (`support::VECTORS`): each seed gives the draft's public key, each encapsulation
//! seed its ciphertext and secret, and decapsulation the same secret.

use orbinum_keys::xwing::{PublicKey1216, SecretKey};

use crate::support::{join, VECTORS};

#[test]
fn draft_11_vectors() {
    for (i, v) in VECTORS.iter().enumerate() {
        let sk = SecretKey::from_seed(hex::decode(v.seed).unwrap().try_into().unwrap());
        let pk = sk.public_key();
        assert_eq!(pk.as_bytes().to_vec(), join(v.pk), "vector {i}: public key");

        let pk = PublicKey1216::from_bytes(&join(v.pk).try_into().unwrap()).expect("valid key");
        let eseed: [u8; 64] = join(v.eseed).try_into().unwrap();
        let (ct, ss) = pk.encapsulate(&eseed);
        assert_eq!(ct.to_vec(), join(v.ct), "vector {i}: ciphertext");
        assert_eq!(hex::encode(ss), v.ss, "vector {i}: encapsulated secret");

        assert_eq!(
            hex::encode(sk.decapsulate(&ct)),
            v.ss,
            "vector {i}: decapsulated secret"
        );
    }
}
