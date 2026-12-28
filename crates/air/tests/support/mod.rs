//! Fixtures shared by the unit and the end-to-end tests. Each binary loads this
//! folder and, of the two below it, its own: `unit/` (toy AIRs and proofs for the
//! components) and `e2e/` (the whole-AIR checks of the soundness suites), so neither
//! carries fixtures it never calls.
//!
//! ```text
//! chain      the chain id the proofs are bound to
//! digest     a canonical digest that depends only on a seed
//! orb        one ORB in base units
//! test_fri   FRI settings for plumbing proofs: fast, not secure
//! transfer   transfer witnesses of a shape, and their field form
//! unshield   unshield witnesses, their paths and their field form
//! ```

mod chain;
mod digest;
mod orb;
mod test_fri;
pub mod transfer;
pub mod unshield;

pub use chain::CHAIN;
pub use digest::digest;
pub use orb::ORB;
pub use test_fri::TEST_FRI;
