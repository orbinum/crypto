//! Orbinum's AIRs, their pinned parameters, and the entry points both sides
//! share: the wallet calls `prove`, the runtime calls `verify`. With a STARK the
//! AIR *is* the verification key, so the node depends on this crate at an exact
//! version.
//!
//! ```text
//! config/     the STARK configuration and its 128 proven bits
//! common/     the embedded permutation, row blocks and constraint gadgets
//! unshield/   one note out of the pool, with change
//! transfer/   two notes into two, with a fee
//! samples     honest witnesses for the node's tests (feature `samples`)
//! ```

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod common;
pub mod config;
#[cfg(any(test, feature = "samples"))]
pub mod samples;
pub mod transfer;
pub mod unshield;
