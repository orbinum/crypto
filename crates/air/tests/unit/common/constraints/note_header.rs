//! `note_header`: under its selector a row's left half must be the note header of
//! the limb registers and the public asset, `header` of the blocks: a change in any
//! position, including the zero tail, fails; so does another public asset.

use orbinum_air::common::constraints::note_header;
use orbinum_air::common::{header, Window, WIDTH};
use orbinum_primitives::value::{limbs, LIMBS};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::unit_support::{holds, matrix, selector, Eval};

const REG: usize = WIDTH;

struct Note;

impl Eval for Note {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        note_header(b, w, 0, REG, 0);
    }
}

fn trace(left: [F; DIGEST]) -> RowMajorMatrix<F> {
    let l = limbs(987_654_321_000);
    matrix(2, REG + LIMBS, |_, col| match col {
        c if c < DIGEST => left[c],
        c if c < WIDTH => F::from_u32(5),
        c => l[c - REG],
    })
}

#[test]
fn the_header_of_the_registers_passes() {
    let h = header(&limbs(987_654_321_000), F::from_u32(3));
    assert!(holds(
        Note,
        &trace(h),
        &[F::from_u32(3)],
        vec![selector(2, &[0, 1])]
    ));
}

#[test]
fn every_position_is_bound() {
    for k in 0..DIGEST {
        let mut h = header(&limbs(987_654_321_000), F::from_u32(3));
        h[k] += F::ONE;
        assert!(
            !holds(Note, &trace(h), &[F::from_u32(3)], vec![selector(2, &[1])]),
            "{k}"
        );
        assert!(holds(
            Note,
            &trace(h),
            &[F::from_u32(3)],
            vec![selector(2, &[])]
        ));
    }
}

#[test]
fn another_public_asset_fails() {
    let h = header(&limbs(987_654_321_000), F::from_u32(3));
    assert!(!holds(
        Note,
        &trace(h),
        &[F::from_u32(4)],
        vec![selector(2, &[0])]
    ));
}
