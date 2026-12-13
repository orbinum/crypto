//! `combine`, seen through encapsulation and decapsulation: the shared secret is
//! `SHA3-256(ss_M ‖ ss_X ‖ ct_X ‖ pk_X ‖ "\./" "/^\")`, rebuilt here from ML-KEM-768
//! and X25519 directly, and neither component's secret alone, nor the hash without
//! X-Wing's label, is the secret.

use ml_kem::array::Array;
use ml_kem::{Decapsulate, MlKem768};
use orbinum_keys::xwing::SecretKey;
use sha3::{Digest, Sha3_256};
use shake::{ExtendableOutput, Shake256, Update, XofReader};
use x25519_dalek::{PublicKey, StaticSecret};

const PK_M: usize = 1184;
const CT_M: usize = 1088;
const LABEL: &[u8; 6] = b"\\.//^\\";

#[test]
fn the_secret_is_sha3_of_both_secrets_the_x25519_parts_and_the_label() {
    for (seed, eseed) in [([0x5a; 32], [0x33; 64]), ([0x01; 32], [0xfe; 64])] {
        let sk = SecretKey::from_seed(seed);
        let pk = sk.public_key();
        let (ct, ss) = pk.encapsulate(&eseed);

        let mut buf = [0u8; 96];
        let mut xof = Shake256::default();
        xof.update(&seed);
        xof.finalize_xof().read(&mut buf);
        let mut d = Array::default();
        d.copy_from_slice(&buf[..64]);
        let dk_m = ml_kem::DecapsulationKey::<MlKem768>::from_seed(d);
        let mut ct_m = ml_kem::Ciphertext::<MlKem768>::default();
        ct_m.copy_from_slice(&ct[..CT_M]);
        let ss_m = dk_m.decapsulate(&ct_m);
        let sk_x = StaticSecret::from(<[u8; 32]>::try_from(&buf[64..]).unwrap());
        let ct_x: [u8; 32] = ct[CT_M..].try_into().unwrap();
        let ss_x = sk_x.diffie_hellman(&PublicKey::from(ct_x));

        let mut input = Vec::new();
        input.extend_from_slice(ss_m.as_slice());
        input.extend_from_slice(ss_x.as_bytes());
        input.extend_from_slice(&ct_x);
        input.extend_from_slice(&pk.as_bytes()[PK_M..]);
        let unlabelled = Sha3_256::digest(&input);
        input.extend_from_slice(LABEL);
        assert_eq!(Sha3_256::digest(&input).as_slice(), &ss);
        assert_eq!(sk.decapsulate(&ct), ss);

        assert_ne!(unlabelled.as_slice(), &ss);
        assert_ne!(ss_m.as_slice(), &ss);
        assert_ne!(ss_x.as_bytes(), &ss);
    }
}
