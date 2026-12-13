//! Transfer witnesses.
//!
//! ```text
//! witness   a transfer of a shape: given inputs and outputs first, value-0 notes after
//! full      every shape's full transfer: N real inputs, N outputs
//! honest    the field form and the public values of an honest witness
//! ```

mod full;
mod honest;
mod witness;

pub use full::full;
pub use honest::honest;
pub use witness::witness;
