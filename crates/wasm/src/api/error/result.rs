//! `Result`: what every function of `api` returns, its error being `Error`.

use super::message::Error;

pub type Result<T> = core::result::Result<T, Error>;
