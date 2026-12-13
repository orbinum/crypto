//! `output_is`: under its selector a row's output must equal the 12 registers or the
//! 12 public values `Source` names; one element off fails, and nowhere else is it
//! checked.

use orbinum_air::common::constraints::{output_is, Source};
use orbinum_air::common::{Window, OUT};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::support::digest;
use crate::unit_support::{holds, matrix, selector, Eval};

const REG: usize = OUT + DIGEST;

struct ToRegister;

impl Eval for ToRegister {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        output_is(b, w, 0, Source::Register(REG));
    }
}

struct ToPublic;

impl Eval for ToPublic {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        output_is(b, w, 0, Source::Public(1));
    }
}

fn trace(out: [F; DIGEST], reg: [F; DIGEST]) -> RowMajorMatrix<F> {
    matrix(2, REG + DIGEST, |_, col| match col {
        c if c >= REG => reg[c - REG],
        c if c >= OUT => out[c - OUT],
        _ => F::ZERO,
    })
}

#[test]
fn an_output_equal_to_its_registers_passes() {
    let d = digest(4);
    assert!(holds(
        ToRegister,
        &trace(d, d),
        &[],
        vec![selector(2, &[0, 1])]
    ));
    let mut off = d;
    off[3] += F::ONE;
    assert!(!holds(
        ToRegister,
        &trace(d, off),
        &[],
        vec![selector(2, &[1])]
    ));
    assert!(holds(
        ToRegister,
        &trace(d, off),
        &[],
        vec![selector(2, &[])]
    ));
}

#[test]
fn an_output_equal_to_its_public_values_passes() {
    let d = digest(4);
    let pv: Vec<F> = [F::ZERO].into_iter().chain(d).collect();
    assert!(holds(
        ToPublic,
        &trace(d, digest(5)),
        &pv,
        vec![selector(2, &[0])]
    ));
    let mut bad = pv.clone();
    bad[DIGEST] += F::ONE;
    assert!(!holds(
        ToPublic,
        &trace(d, digest(5)),
        &bad,
        vec![selector(2, &[0])]
    ));
}
