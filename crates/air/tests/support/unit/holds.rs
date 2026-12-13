//! `holds`: every constraint of `gadget` holds on every row of `trace`, with `pv`
//! and the `periodic` selector columns.

use orbinum_primitives::F;
use p3_air::check_all_constraints;
use p3_matrix::dense::RowMajorMatrix;

use super::eval::Eval;
use super::toy::Toy;

pub fn holds<G: Eval>(
    gadget: G,
    trace: &RowMajorMatrix<F>,
    pv: &[F],
    periodic: Vec<Vec<F>>,
) -> bool {
    let air = Toy {
        gadget,
        width: trace.width,
        num_pv: pv.len(),
        periodic,
    };
    check_all_constraints(&air, trace, pv, None).is_ok()
}
