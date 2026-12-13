//! Unit tests of `common::permutation`.
//!
//! ```text
//! round_constants   the rounds the optimized constants hold
//! air               P2Air::eval on a toy AIR: honest pairs pass, any changed cell fails
//! p2_air            the protocol's P2Air accepts the protocol's permutation only
//! even_column       1 on even rows
//! p2_trace          two rows per input, and the native permutation's output
//! row_output        the output read at any trace width
//! ```

mod air;
mod even_column;
mod p2_air;
mod p2_trace;
mod round_constants;
mod row_output;
