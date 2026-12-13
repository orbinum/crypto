//! `raw`: the field form of an honest witness.

use orbinum_air::unshield::{RawUnshield, UnshieldWitness};

pub fn raw(w: &UnshieldWitness) -> RawUnshield {
    w.raw().unwrap()
}
