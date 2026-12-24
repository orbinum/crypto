//! What every production proof is made with.
//!
//! `PARAMS`: at least 128 proven bits for every transfer shape and the unshield;
//! the taller traces of the 4 → 4 and 8 → 8 transfers lose one or two bits in the
//! commit phase, which 4 bits of commit grinding restore (131, 130 and 130 bits).
//! Changing any field changes every proof.
//!
//! `PROVER_ENTROPY_BYTES`: the randomness of one proof, two 32-byte seeds (leaf
//! salts, FRI masks). The prover takes it from its caller, which draws it from a
//! CSPRNG (`crypto.getRandomValues` in the wallet).
//!
//! `CHAIN_ID_BYTES`: the chain's id every proof is bound to, its genesis hash.

use super::fri_settings::FriSettings;

pub const PROVER_ENTROPY_BYTES: usize = 64;

pub const CHAIN_ID_BYTES: usize = 32;

pub const PARAMS: FriSettings = FriSettings {
    log_blowup: 5,
    num_queries: 52,
    max_log_arity: 2,
    log_final_poly_len: 4,
    batch_pow_bits: 12,
    commit_pow_bits: 4,
    query_pow_bits: 12,
    ood_pow_bits: 12,
};
