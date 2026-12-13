//! `Proof`: a Plonky3 proof under `Config`, what `common::proof` encodes with
//! postcard.

use super::config_type::Config;

pub type Proof = p3_uni_stark::Proof<Config>;
