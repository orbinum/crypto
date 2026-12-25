//! What both AIRs' entry points share.
//!
//! ```text
//! prove_error    ProveError: why `prove` refused
//! verify_error   VerifyError: why `verify` refused
//! wire/          the bytes of a proof: fixed-width integers, LEB128 lengths
//! encode         a proof as bytes
//! decode         bytes as a proof, with the runtime's checks first
//! ```

mod decode;
mod encode;
mod prove_error;
mod verify_error;
pub mod wire;

pub use decode::decode;
pub use encode::encode;
pub use prove_error::ProveError;
pub use verify_error::VerifyError;
