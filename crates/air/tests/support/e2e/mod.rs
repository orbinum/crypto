//! Fixtures only the end-to-end tests load (`e2e/main.rs`): whole witnesses checked
//! against their AIR, and the call spend's witnesses and trace surgery.
//!
//! ```text
//! transfer   a transfer witness checked against its AIR, honest or not
//! unshield   an unshield witness checked against its AIR, honest or not
//! call       call-spend witnesses, and permutations rewritten inside a trace
//! proof      a proof's bytes reshaped the way a prover could
//! ```

pub mod call;
pub mod proof;
pub mod transfer;
pub mod unshield;
