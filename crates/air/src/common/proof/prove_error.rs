//! `ProveError`: the witness was refused; the entropy was all zeros (`Entropy`, a
//! broken source); the chain id was all zeros (`Chain`, no chain's genesis hash); or
//! Plonky3 refused to prove (an unsatisfied constraint shows up there in debug builds;
//! in release it yields a proof the verifier rejects).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProveError<W> {
    Witness(W),
    Entropy,
    Chain,
    Prover,
}
