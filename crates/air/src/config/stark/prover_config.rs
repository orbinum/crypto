//! `prover_config`: the configuration a proof of AIR `air_id` on chain `chain` is made
//! with, masked by `seeds`, which only `prover_seeds` makes.

use super::config::config;
use super::config_type::Config;
use super::seeds::ProverSeeds;
use crate::config::params::{FriSettings, CHAIN_ID_BYTES};

pub fn prover_config(
    s: &FriSettings,
    air_id: &str,
    chain: &[u8; CHAIN_ID_BYTES],
    seeds: &ProverSeeds,
) -> Config {
    config(s, air_id, chain, &seeds.0)
}
