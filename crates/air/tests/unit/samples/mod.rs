//! Unit tests of `samples` (feature `samples`).
//!
//! ```text
//! digest          canonical, seeded, deterministic
//! path            the tree's depth, seeded siblings and directions
//! unshield        an honest unshield with change
//! unshield_call   the same spend into a call account
//! transfer        an honest 2 → 2 transfer
//! transfer_of     an honest full transfer of every shape
//! ```

mod digest;
mod path;
mod transfer;
mod transfer_of;
mod unshield;
mod unshield_call;
