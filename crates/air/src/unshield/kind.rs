//! `Kind`: the two unshield statements. `Plain`: an unshield or a bound spend that
//! names its recipient. `Call`: a bound spend whose recipient is a keyless call
//! account; the proof also derives `view = C(tag(VIEW), SK)` and publishes
//! `call = C(view, [CALL, index, 0…])` from the same `SK` the nullifier key derives from, so
//! only the note's owner can spend into, or from, that account.
//!
//! `air_id`: the name the node registers each under. `num_pv`: `Call` adds the
//! call digest. `num_periodic`: `Call` adds the selectors of its two rows.

use orbinum_primitives::DIGEST_ELEMS as DIGEST;

use super::layout::{AIR_ID, CALL_AIR_ID, NUM_PERIODIC, NUM_PERIODIC_CALL, NUM_PV};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Call,
}

impl Kind {
    pub const fn air_id(self) -> &'static str {
        match self {
            Kind::Plain => AIR_ID,
            Kind::Call => CALL_AIR_ID,
        }
    }

    pub const fn num_pv(self) -> usize {
        match self {
            Kind::Plain => NUM_PV,
            Kind::Call => NUM_PV + DIGEST,
        }
    }

    pub const fn num_periodic(self) -> usize {
        match self {
            Kind::Plain => NUM_PERIODIC,
            Kind::Call => NUM_PERIODIC_CALL,
        }
    }
}
