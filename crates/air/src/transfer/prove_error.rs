//! `ProveError`: `common::ProveError` over the transfer's `WitnessError`.

use super::witness_error::WitnessError;

pub type ProveError = crate::common::ProveError<WitnessError>;
