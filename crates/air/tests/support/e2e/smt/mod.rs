//! The SMT check (`e2e/smt_specs.rs`): each AIR's constraints, unrolled over every row
//! of its trace with the permutation left free, as linear integer arithmetic; cvc5
//! then finds no trace the AIR accepts that breaks a claim of its specification.
//!
//! ```text
//! var        Var: a trace cell or a public value
//! poly       Poly: a polynomial over KoalaBear in those variables
//! instance   Instance: one constraint on one row, as its factors
//! unroll     unroll: every constraint on every row; the permutation's own left out
//! merge      Merge: variables the constraints make equal, and the ones they fix
//! term       Term: a polynomial as an integer term, split on bits and carries
//! encoded    Encoded, Hypothesis: the hypotheses and how each constraint was encoded
//! encode     encode: the unrolled constraints as hypotheses, exact or weakened
//! expr       Expr: a specification's terms and formulas
//! claims     Claims: a specification, each claim checked apart
//! cvc5       solve: one script through cvc5
//! ```

mod claims;
mod cvc5;
mod encode;
mod encoded;
mod expr;
mod instance;
mod merge;
mod poly;
mod term;
mod unroll;
mod var;

pub use claims::Claims;
pub use encode::encode;
pub use encoded::Encoded;
pub use expr::Expr;
pub use unroll::unroll;
pub use var::Var;
