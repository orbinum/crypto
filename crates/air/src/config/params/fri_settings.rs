//! `FriSettings`: the FRI parameters of a proof: blowup, queries, folding arity,
//! final polynomial length and the grinding bits of each phase.
//!
//! `fri`: Plonky3's `FriParameters` of these settings over `mmcs`. The
//! out-of-domain grinding (`ood_pow_bits`) is not among them: `config` sets it on
//! the STARK configuration and `security` counts it.

use p3_fri::FriParameters;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FriSettings {
    pub log_blowup: usize,
    pub num_queries: usize,
    pub max_log_arity: usize,
    pub log_final_poly_len: usize,
    pub batch_pow_bits: usize,
    pub commit_pow_bits: usize,
    pub query_pow_bits: usize,
    pub ood_pow_bits: usize,
}

impl FriSettings {
    pub(crate) fn fri<M>(&self, mmcs: M) -> FriParameters<M> {
        FriParameters {
            log_blowup: self.log_blowup,
            log_final_poly_len: self.log_final_poly_len,
            max_log_arity: self.max_log_arity,
            num_queries: self.num_queries,
            batch_proof_of_work_bits: self.batch_pow_bits,
            commit_proof_of_work_bits: self.commit_pow_bits,
            query_proof_of_work_bits: self.query_pow_bits,
            mmcs,
        }
    }
}
