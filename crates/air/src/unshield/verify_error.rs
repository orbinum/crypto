//! `VerifyError`: `common::VerifyError` over the unshield's `StatementError`.

use super::statement_error::StatementError;

pub type VerifyError = crate::common::VerifyError<StatementError>;
