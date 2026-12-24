//! The FRI settings every proof is made with.
//!
//! ```text
//! fri_settings   FriSettings: the FRI parameters, and Plonky3's form of them
//! pinned         PARAMS, the settings of every proof, the prover's entropy and the chain's id
//! rows_for_zk    the smallest trace height that leaves the ZK masks room
//! ```

mod fri_settings;
mod pinned;
mod rows_for_zk;

pub use fri_settings::FriSettings;
pub use pinned::{CHAIN_ID_BYTES, PARAMS, PROVER_ENTROPY_BYTES};
pub use rows_for_zk::rows_for_zk;
