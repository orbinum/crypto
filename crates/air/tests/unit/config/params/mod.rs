//! Unit tests of `config::params`.
//!
//! ```text
//! fri_settings   the pinned settings, and every one of them reaching the soundness
//! rows_for_zk    the smallest power of two with room for the ZK masks
//! zk_budget      the production queries within the masks' degrees of freedom, arity 8 past them
//! ```

mod fri_settings;
mod rows_for_zk;
mod zk_budget;
