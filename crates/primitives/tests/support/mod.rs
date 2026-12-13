//! Fixtures shared by the unit and the end-to-end tests.
//!
//! ```text
//! rng   SplitMix64, the fixed generator the pinned vectors' inputs come from
//! ```

mod rng;

pub use rng::Rng;
