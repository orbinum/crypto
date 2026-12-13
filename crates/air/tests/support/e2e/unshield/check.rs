//! `check`: the constraint report of `raw`'s trace against `pv` under the plain AIR
//! at `MIN_ROWS`.

use orbinum_air::unshield::{RawUnshield, UnshieldAir, MIN_ROWS};
use orbinum_primitives::F;
use p3_air::{check_all_constraints, ConstraintReport};

pub fn check(raw: &RawUnshield, pv: &[F]) -> ConstraintReport {
    check_all_constraints(
        &UnshieldAir::with_rows(MIN_ROWS),
        &raw.trace(MIN_ROWS),
        pv,
        None,
    )
}
