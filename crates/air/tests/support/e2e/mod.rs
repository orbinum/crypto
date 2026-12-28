//! Fixtures only the end-to-end tests load (`e2e/main.rs`): whole witnesses checked
//! against their AIR, the call spend's witnesses and trace surgery, the
//! constraint-necessity search and the SMT check.
//!
//! ```text
//! transfer   a transfer witness checked against its AIR, honest or not
//! unshield   an unshield witness checked against its AIR, honest or not
//! call       call-spend witnesses, and permutations rewritten inside a trace
//! proof      a proof's bytes reshaped the way a prover could
//! necessity  per constraint, a trace that breaks only it and changes the statement
//! smt        each AIR's constraints as integer arithmetic, its claims checked by cvc5
//! ```

pub mod call;
pub mod necessity;
pub mod proof;
pub mod smt;
pub mod transfer;
pub mod unshield;
