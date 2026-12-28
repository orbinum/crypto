//! The end-to-end tests of `orbinum-air`: whole witnesses against whole AIRs,
//! and proofs from `prove` through `verify`. Run with `--release` (and
//! `--features samples` for `pinned_proofs`): the production parameters take
//! seconds per proof in a debug build.
//!
//! ```text
//! unshield_soundness        the unshield AIR: honest cases and every attack
//! unshield_call_soundness   the call spend's AIR: honest call spends and stolen calls
//! transfer_soundness        the transfer AIR, every shape: honest cases and every attack
//! nullifier_key_soundness   both spend AIRs: the nullifier key binds the spending key
//! position_soundness        both spend AIRs: the nullifier hashes the leaf's position
//! constraint_necessity      every AIR: each constraint, deleted, admits a false statement
//!                           (ignored: run when an AIR changes)
//! smt_specs                 every AIR: cvc5 finds no trace that breaks its specification
//!                           (ignored: needs cvc5)
//! unshield                  unshield proofs: bound public values, randomized, production
//! unshield_call             call proofs: kinds that do not mix, production
//! transfer                  transfer proofs, every shape, and shapes that do not mix
//! hedged_prover             both provers: zero entropy refused, retries repeat, masks per statement
//! malformed_proofs          reshaped, flipped and cut proofs: refused, never a panic
//! pinned_proofs             the sample proofs, byte for byte (feature `samples`, and
//!                           the sequential prover: not with `parallel`)
//! support                   fixtures (`../support`), and the e2e tests' own (`../support/e2e`)
//! ```

#[path = "../support/e2e/mod.rs"]
mod e2e_support;
#[path = "../support/mod.rs"]
mod support;

mod constraint_necessity;
mod hedged_prover;
mod malformed_proofs;
mod nullifier_key_soundness;
#[cfg(all(feature = "samples", not(feature = "parallel")))]
mod pinned_proofs;
mod position_soundness;
mod smt_specs;
mod transfer;
mod transfer_soundness;
mod unshield;
mod unshield_call;
mod unshield_call_soundness;
mod unshield_soundness;
