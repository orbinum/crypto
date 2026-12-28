//! The FRI settings every proof is made with.
//!
//! ```text
//! fri_settings   FriSettings: the FRI parameters, and Plonky3's form of them
//! pinned         PARAMS, the settings of every proof, their proven-bits floor, the prover's
//!                entropy and the chain's id
//! rows_for_zk    the smallest trace height that leaves the ZK masks room
//! zk_budget      zk_budget_holds: the queries open no more points of a mask than its degrees
//!                of freedom
//! ```

mod fri_settings;
mod pinned;
mod rows_for_zk;
mod zk_budget;

pub use fri_settings::FriSettings;
pub use pinned::{CHAIN_ID_BYTES, MIN_PROVEN_BITS, PARAMS, PROVER_ENTROPY_BYTES};
pub use rows_for_zk::rows_for_zk;
pub use zk_budget::zk_budget_holds;
