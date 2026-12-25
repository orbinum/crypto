//! `position`: POS follows `POS' = (1 − reset)·POS + weight·BIT'` on every transition:
//! the column `positions` fills passes, a changed POS fails, and a changed bit fails
//! only where it is weighted.

use orbinum_air::common::constraints::position;
use orbinum_air::common::{positions, Window};
use orbinum_primitives::F;
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::unit_support::{holds, Eval};

const POS: usize = 0;
const BIT: usize = 1;
const ROWS: usize = 8;

struct Position;

impl Eval for Position {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        position(b, w, 0, 1, BIT, POS);
    }
}

fn periodic() -> Vec<Vec<F>> {
    let f = |xs: [u32; ROWS]| xs.map(F::from_u32).to_vec();
    vec![f([0, 1, 0, 0, 0, 0, 0, 0]), f([0, 1, 0, 2, 0, 4, 0, 0])]
}

fn trace(bits: [u32; ROWS]) -> RowMajorMatrix<F> {
    let mut values: Vec<F> = bits
        .iter()
        .flat_map(|&b| [F::from_u32(9), F::from_u32(b)])
        .collect();
    let p = periodic();
    positions(&mut values, 2, POS, BIT, &p[0], &p[1]);
    RowMajorMatrix::new(values, 2)
}

#[test]
fn the_filled_column_passes_and_spells_the_bits() {
    let t = trace([1, 0, 1, 0, 1, 0, 1, 1]);
    assert!(holds(Position, &t, &[], periodic()));
    assert_eq!(t.values[(ROWS - 1) * 2 + POS], F::from_u32(7));
}

#[test]
fn a_changed_position_fails() {
    for row in 1..ROWS {
        let mut t = trace([1, 0, 1, 0, 1, 0, 1, 1]);
        t.values[row * 2 + POS] += F::ONE;
        assert!(!holds(Position, &t, &[], periodic()), "{row}");
    }
}

#[test]
fn a_changed_bit_fails_only_where_weighted() {
    for row in 1..ROWS {
        let mut t = trace([1, 0, 1, 0, 1, 0, 1, 1]);
        t.values[row * 2 + BIT] += F::ONE;
        let weighted = periodic()[1][row - 1] != F::ZERO;
        assert_eq!(holds(Position, &t, &[], periodic()), !weighted, "{row}");
    }
}
