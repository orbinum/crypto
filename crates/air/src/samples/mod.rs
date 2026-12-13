//! Deterministic honest witnesses, for tests and benchmarks of the crates that
//! verify these proofs (the node's pallets). Not for production: every secret
//! here is public.
//!
//! ```text
//! digest          a canonical digest from a seed
//! path            a depth-20 path with seeded siblings
//! unshield        an unshield of a 1000-unit note, with change
//! unshield_call   the same spend into a call account
//! transfer        a 2 → 2 transfer
//! transfer_of     a full transfer of a shape
//! ```

mod digest;
mod path;
mod transfer;
mod transfer_of;
mod unshield;
mod unshield_call;

pub use digest::digest;
pub use path::path;
pub use transfer::transfer;
pub use transfer_of::transfer_of;
pub use unshield::unshield;
pub use unshield_call::unshield_call;
