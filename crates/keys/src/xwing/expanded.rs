//! `Expanded`: what `expand` makes of a seed: ML-KEM-768's decapsulation key and the
//! X25519 key pair. The secret keys wipe themselves on drop.

use x25519_dalek::{PublicKey, StaticSecret};

use super::expand::DkM;

pub(super) struct Expanded {
    pub dk_m: DkM,
    pub sk_x: StaticSecret,
    pub pk_x: PublicKey,
}
