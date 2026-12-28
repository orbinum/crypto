//! What every production proof is made with.
//!
//! `PARAMS`: at least `MIN_PROVEN_BITS` (132) proven bits for every AIR at its height
//! under the DKT26 bound, 128 to 131 under BCHKS25: 135 for the unshield, the call and
//! the 2 → 2 transfer, 134 for the 4 → 4 and 8 → 8, whose taller traces lose a bit in
//! the commit phase. Grinding buys the margin over 128: 16 bits in the batch, query and
//! out-of-domain phases, 8 in each commit round. Changing any field changes every
//! proof.
//!
//! The settings also keep the proof zero-knowledge by a conservative count
//! (`zk_budget_holds`, asserted at compile time): the queries never open more points of a
//! mask than it has degrees of freedom.
//!
//! `PROVER_ENTROPY_BYTES`: the randomness of one proof, two 32-byte seeds (leaf
//! salts, FRI masks). The prover takes it from its caller, which draws it from a
//! CSPRNG (`crypto.getRandomValues` in the wallet).
//!
//! `CHAIN_ID_BYTES`: the chain's id every proof is bound to, its genesis hash.

use super::fri_settings::FriSettings;
use super::zk_budget::zk_budget_holds;

pub const MIN_PROVEN_BITS: usize = 132;

pub const PROVER_ENTROPY_BYTES: usize = 64;

pub const CHAIN_ID_BYTES: usize = 32;

pub const PARAMS: FriSettings = FriSettings {
    log_blowup: 5,
    num_queries: 52,
    max_log_arity: 2,
    log_final_poly_len: 4,
    batch_pow_bits: 16,
    commit_pow_bits: 8,
    query_pow_bits: 16,
    ood_pow_bits: 16,
};

const _: () = assert!(zk_budget_holds(&PARAMS));
