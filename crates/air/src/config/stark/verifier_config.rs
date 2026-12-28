//! `verifier_config`: the configuration a proof of AIR `air_id` on chain `chain` is
//! verified with. A verifier draws no randomness, so its masking seeds are zeros, which
//! anyone knows: it verifies only. A proof made with it is not zero-knowledge; proofs are
//! made with `prover_config`.

use super::config::config;
use super::config_type::Config;
use crate::config::params::{FriSettings, CHAIN_ID_BYTES, PROVER_ENTROPY_BYTES};

pub fn verifier_config(s: &FriSettings, air_id: &str, chain: &[u8; CHAIN_ID_BYTES]) -> Config {
    config(s, air_id, chain, &[0; PROVER_ENTROPY_BYTES])
}
