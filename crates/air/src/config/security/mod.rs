//! Soundness from `p3-security`: proven (round-by-round, Johnson regime) and
//! conjectured.
//!
//! ```text
//! security_bits   SecurityBits: the proven and the conjectured bits
//! soundness       security: both, for an AIR under some settings
//! ```

mod security_bits;
mod soundness;

pub use security_bits::SecurityBits;
pub use soundness::security;
