//! `ProverSeeds`: the 64 bytes a proof is masked with. Only `prover_seeds` makes them, hedged
//! on the statement, the witness and the caller's entropy, so `prover_config` never masks a
//! proof with seeds a caller chose (zeros, a constant, the verifier's). They are compared in
//! constant time, print nothing, and are wiped when dropped.

use core::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::config::params::PROVER_ENTROPY_BYTES;

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct ProverSeeds(pub(super) [u8; PROVER_ENTROPY_BYTES]);

impl PartialEq for ProverSeeds {
    fn eq(&self, other: &Self) -> bool {
        self.0
            .iter()
            .zip(other.0.iter())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
    }
}

impl Eq for ProverSeeds {}

impl fmt::Debug for ProverSeeds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProverSeeds(..)")
    }
}
