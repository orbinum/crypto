//! `transcript`: the bytes the Fiat–Shamir transcript starts from, before any
//! commitment: a domain label and the AIR's name, each length-prefixed, the FRI
//! settings and the configuration's sizes as `u64` words, and the chain's id (its
//! genesis hash). Plonky3 binds the AIR's shape, not its identity, its settings or
//! the chain; seeded this way, a proof verifies only under the AIR, the settings
//! and the chain it was made for, so it never replays on another network, a fork
//! with another genesis, or an AIR that would accept the same public values.

use alloc::vec::Vec;

use super::sizes::{CAP_HEIGHT, DIGEST_WORDS, EXT_DEGREE, NUM_RANDOM_CODEWORDS, SALT_ELEMS};
use crate::config::params::{FriSettings, CHAIN_ID_BYTES};

const DOMAIN: &[u8] = b"orbinum/stark-transcript/v1";

pub fn transcript(s: &FriSettings, air_id: &str, chain: &[u8; CHAIN_ID_BYTES]) -> Vec<u8> {
    let words = [
        s.log_blowup,
        s.num_queries,
        s.max_log_arity,
        s.log_final_poly_len,
        s.batch_pow_bits,
        s.commit_pow_bits,
        s.query_pow_bits,
        s.ood_pow_bits,
        EXT_DEGREE,
        DIGEST_WORDS,
        SALT_ELEMS,
        CAP_HEIGHT,
        NUM_RANDOM_CODEWORDS,
    ];
    let mut t = Vec::with_capacity(16 + DOMAIN.len() + air_id.len() + 8 * words.len() + 32);
    for part in [DOMAIN, air_id.as_bytes()] {
        t.extend_from_slice(&(part.len() as u64).to_le_bytes());
        t.extend_from_slice(part);
    }
    for w in words {
        t.extend_from_slice(&(w as u64).to_le_bytes());
    }
    t.extend_from_slice(chain);
    t
}
