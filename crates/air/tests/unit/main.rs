//! The unit tests of `orbinum-air`, one file per source file. Run with
//! `--release` (and `--features samples` for `samples`): the AIR tests evaluate
//! every constraint over whole traces.
//!
//! ```text
//! config    the FRI settings, their soundness, SHA3, the STARK configuration
//! common    the blocks, the gadgets, the permutation, the proof encoding, the window
//! unshield  the unshield's layout, AIR, witness, statement, trace and entry points
//! transfer  the transfer's shapes, layout, AIR, witness, statement, trace and entry points
//! samples   the node's sample witnesses (feature `samples`)
//! support   fixtures (`../support`), and the unit tests' own toy AIRs (`../support/unit`)
//! ```

extern crate alloc;

#[path = "../support/mod.rs"]
mod support;
#[path = "../support/unit/mod.rs"]
mod unit_support;

mod common;
mod config;
#[cfg(feature = "samples")]
mod samples;
mod transfer;
mod unshield;
