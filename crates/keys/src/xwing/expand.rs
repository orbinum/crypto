//! `expand`: one of the two pieces both sides share, a 32-byte seed into the ML-KEM
//! decapsulation key and the X25519 key pair: `SHAKE256(sk, 96 bytes) → d ‖ z ‖ sk_X`.
//! Every copy of the seed is wiped once used; the keys wipe themselves on drop (ml-kem's
//! `zeroize` feature, x25519-dalek's).
//!
//! `Expanded`: what `expand` returns. `DkM`: ML-KEM-768's decapsulation key.

use ml_kem::array::Array;
use ml_kem::MlKem768;
use shake::{ExtendableOutput, Shake256, Update, XofReader};
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroize;

use super::sizes::SECRET_KEY_BYTES;

pub(super) type DkM = ml_kem::DecapsulationKey<MlKem768>;

pub(super) struct Expanded {
    pub dk_m: DkM,
    pub sk_x: StaticSecret,
    pub pk_x: PublicKey,
}

pub(super) fn expand(sk: &[u8; SECRET_KEY_BYTES]) -> Expanded {
    let mut buf = [0u8; 96];
    let mut xof = Shake256::default();
    xof.update(sk);
    xof.finalize_xof().read(&mut buf);
    let mut seed = Array::default();
    seed.copy_from_slice(&buf[..64]);
    let dk_m = DkM::from_seed(seed);
    seed.zeroize();
    let sk_x = StaticSecret::from(<[u8; 32]>::try_from(&buf[64..96]).unwrap());
    let pk_x = PublicKey::from(&sk_x);
    buf.zeroize();
    Expanded { dk_m, sk_x, pk_x }
}
