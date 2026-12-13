//! `TEST_FRI`: cheap parameters (plumbing, not security): proofs that check what is
//! bound and what is randomized without paying for 128 bits.

use orbinum_air::config::FriSettings;

pub const TEST_FRI: FriSettings = FriSettings {
    log_blowup: 2,
    num_queries: 8,
    max_log_arity: 1,
    log_final_poly_len: 0,
    batch_pow_bits: 0,
    commit_pow_bits: 0,
    query_pow_bits: 0,
    ood_pow_bits: 0,
};
