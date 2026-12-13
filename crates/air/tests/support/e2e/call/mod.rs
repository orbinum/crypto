//! The call spend's witnesses, and consistent rewrites of its trace.
//!
//! ```text
//! plain            a plain spend of 1000 units of asset 0
//! called           the same spend into a call account
//! call_check       a trace satisfies the call AIR
//! with_input       permutation `p` of a trace recomputed from another input
//! with_call_input  the call row recomputed from another input
//! output_of        the digest a permutation input compresses to
//! ```

mod call_check;
mod called;
mod output_of;
mod plain;
mod with_call_input;
mod with_input;

pub use call_check::call_check;
pub use called::called;
pub use output_of::output_of;
pub use plain::plain;
pub use with_call_input::with_call_input;
pub use with_input::with_input;
