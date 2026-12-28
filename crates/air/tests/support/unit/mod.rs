//! Fixtures only the unit tests load (`unit/main.rs`): a toy AIR that runs one
//! gadget over a small trace, and toy proofs.
//!
//! ```text
//! eval            Eval: a gadget call, what a toy AIR runs
//! toy             Toy: an AIR of a given width that runs one gadget
//! holds           a gadget's constraints hold on every row of a trace
//! matrix          a trace from a function of row and column
//! selector        a periodic column, 1 on some rows
//! steady          a two-column toy AIR whose columns hold one value
//! toy_proof       a proof of the steady AIR under `TEST_FRI`, an AIR name and a chain
//! toy_proof_with  a proof of the steady AIR made with a given configuration
//! toy_verifies    a proof verifies against the steady AIR, under an AIR name and a chain
//! ```

mod eval;
mod holds;
mod matrix;
mod selector;
mod steady;
mod toy;
mod toy_proof;
mod toy_proof_with;
mod toy_verifies;

pub use eval::Eval;
pub use holds::holds;
pub use matrix::matrix;
pub use selector::selector;
pub use steady::TOY_ROWS;
pub use toy_proof::toy_proof;
pub use toy_proof_with::toy_proof_with;
pub use toy_verifies::toy_verifies;
