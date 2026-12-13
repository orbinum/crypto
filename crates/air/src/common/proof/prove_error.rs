//! `ProveError`: the witness was refused, or Plonky3 refused to prove (an
//! unsatisfied constraint shows up there in debug builds; in release it yields a
//! proof the verifier rejects).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProveError<W> {
    Witness(W),
    Prover,
}
