//! `check`: the constraint report of `raw`'s trace against `pv`, at the shape's
//! height.

use orbinum_air::transfer::{RawTransfer, TransferAir};
use orbinum_primitives::F;
use p3_air::{check_all_constraints, ConstraintReport};

pub fn check(raw: &RawTransfer, pv: &[F]) -> ConstraintReport {
    let rows = raw.shape.rows();
    check_all_constraints(
        &TransferAir::with_rows(raw.shape, rows),
        &raw.trace(rows),
        pv,
        None,
    )
}
