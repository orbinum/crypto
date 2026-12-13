//! `range`: the 26 bits must be boolean and rebuild the target, `limb_bits` of the
//! blocks for a limb below 2^26; a limb of 2^26 or more, or a negative one, has no
//! such bits; under `top`, bits 24 and 25 must be clear.

use orbinum_air::common::constraints::range;
use orbinum_air::common::{limb_bits, Window};
use orbinum_primitives::value::LIMB_BITS;
use orbinum_primitives::F;
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::unit_support::{holds, matrix, selector, Eval};

const TARGET: usize = LIMB_BITS;

struct Range;

impl Eval for Range {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        range(b, w, 0, w.local[TARGET].clone(), 0);
    }
}

fn trace(bits: [F; LIMB_BITS], target: F) -> RowMajorMatrix<F> {
    matrix(2, TARGET + 1, |_, col| {
        if col == TARGET {
            target
        } else {
            bits[col]
        }
    })
}

#[test]
fn the_bits_of_a_limb_rebuild_it() {
    for v in [0u32, 1, 77_777, (1 << LIMB_BITS) - 1] {
        let limb = F::from_u32(v);
        assert!(holds(
            Range,
            &trace(limb_bits(limb), limb),
            &[],
            vec![selector(2, &[])]
        ));
    }
}

#[test]
fn a_limb_out_of_range_has_no_bits() {
    for limb in [F::from_u32(1 << LIMB_BITS), F::NEG_ONE] {
        assert!(!holds(
            Range,
            &trace(limb_bits(limb), limb),
            &[],
            vec![selector(2, &[])]
        ));
    }
    let mut bits = limb_bits(F::from_u32(1));
    bits[0] = F::TWO;
    bits[1] = F::NEG_ONE;
    assert!(!holds(
        Range,
        &trace(bits, F::ZERO),
        &[],
        vec![selector(2, &[])]
    ));
}

#[test]
fn a_top_limb_holds_24_bits() {
    let fits = F::from_u32((1 << 24) - 1);
    let over = F::from_u32(1 << 24);
    let top = || vec![selector(2, &[0, 1])];
    assert!(holds(Range, &trace(limb_bits(fits), fits), &[], top()));
    assert!(!holds(Range, &trace(limb_bits(over), over), &[], top()));
    assert!(holds(
        Range,
        &trace(limb_bits(over), over),
        &[],
        vec![selector(2, &[])]
    ));
}
