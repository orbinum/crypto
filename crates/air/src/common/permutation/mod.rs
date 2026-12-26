//! The protocol's permutation every AIR embeds: Poseidon1 over KoalaBear, width
//! 24, x^3, 4 + 4 full rounds and 40 partial, with the primitives' constants
//! (`orbinum_primitives::constants`).
//!
//! One permutation spans two rows. Its columns (the `Poseidon1Cols` layout,
//! without the output lanes past the digest, which nothing reads) are cut in half:
//! the even row holds the first `P2` (input, the 4 initial full rounds, the first
//! partial rounds) and the odd row the last `P2` (the remaining partial rounds and
//! the 4 final full rounds, the last of them only the digest's lanes).
//! The constraints run on the even row, reading the odd row as `next`, gated by
//! a period-2 selector; that lifts the degree from 3 to 3.5 (→ 4), which with
//! zero knowledge keeps the same 4 quotient chunks.
//!
//! ```text
//! layout            the column counts of a permutation and of one row
//! round_constants   the round constants, in the form the AIR and its trace use
//! air               P2Air: the permutation constraints of a row pair
//! p2_air            the P2Air of the protocol's constants
//! even_column       the period-2 selector of the even rows
//! p2_trace          the permutation columns of a trace
//! row_output        a permutation's output (the digest's lanes), read from a trace
//! ```

mod air;
mod even_column;
mod layout;
mod p2_air;
mod p2_trace;
mod round_constants;
mod row_output;

pub use air::P2Air;
pub use even_column::even_column;
pub use layout::{OUT, P2, P2_FULL, P2_KEPT, SBOX_DEGREE, SBOX_REGISTERS, UNREAD, WIDTH};
pub use p2_air::p2_air;
pub use p2_trace::p2_trace;
pub use round_constants::round_constants;
pub use row_output::row_output;
