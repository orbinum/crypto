//! `call_check`: `trace` and `pv` satisfy every constraint of the call AIR at
//! `MIN_ROWS`.

use orbinum_air::unshield::{Kind, UnshieldAir, MIN_ROWS};
use orbinum_primitives::F;
use p3_air::check_all_constraints;
use p3_matrix::dense::RowMajorMatrix;

pub fn call_check(trace: &RowMajorMatrix<F>, pv: &[F]) -> bool {
    check_all_constraints(&UnshieldAir::of(Kind::Call, MIN_ROWS), trace, pv, None).is_ok()
}
