//! The constraint-necessity search (`e2e/constraint_necessity.rs`): for one constraint,
//! or a group of them, a trace that breaks only those constraints and changes the
//! public values. Deleting them would let that false statement through.
//!
//! ```text
//! value_builder   ValueBuilder: an AIR evaluated on two concrete rows, every constraint's value kept
//! probe           Probe: a trace and its public values, changed cell by cell; Cell, Fail, Probed
//! reads           reads: the cells each (row, constraint) depends on
//! context         Context: reads, the rows each constraint is active on, the unread constraints
//! attack          attack: one change, then every other failure repaired
//! binary_move     binary_move: a repair through bits weighted by powers of two
//! search          find_attack: attacks from the rows nearest the public values outwards
//! outcome         necessity, Outcome: every constraint and group of an AIR, over some traces
//! ```

mod attack;
mod binary_move;
mod context;
mod outcome;
mod probe;
mod reads;
mod search;
mod value_builder;

pub use outcome::{necessity, Outcome};
