//! u128 values in a 31-bit field: 5 limbs of 26 bits, the top one holding 24.
//! The AIRs range-check every limb, so conservation of value holds over the
//! integers and not only modulo p.
//!
//! ```text
//! layout       the number of limbs and their widths
//! limbs        a u128 as its five limbs
//! from_limbs   five limbs back to the u128, `None` past their ranges
//! ```

mod from_limbs;
mod layout;
mod limbs;

pub use from_limbs::from_limbs;
pub use layout::{LIMBS, LIMB_BITS, TOP_LIMB_BITS};
pub use limbs::limbs;
