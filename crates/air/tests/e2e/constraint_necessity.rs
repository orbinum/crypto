//! Constraint necessity, every AIR: for each constraint, a trace that breaks only
//! that constraint and changes the public values. Deleting a constraint that has
//! one would let a false statement through, so the constraint is needed. The
//! search (`../support/e2e/necessity`) starts from honest traces, breaks the
//! constraint with one change, and repairs every other failure.
//!
//! Each test asserts the whole outcome:
//! - no constraint is dead: each one fails for some change of some cell;
//! - `UNREAD` (220–231) needs no search: the permutation's last full round defines
//!   all 24 output lanes, the AIRs read the 12 of the digest, and nothing reads
//!   lanes 12–23. Deleting their constraints frees cells no other constraint reads;
//! - the register constancies are needed as a group, not one by one: 268–283 in the
//!   unshield and the call (NOTE, CHANGE, CARRY, INV, NZ), 268–274 in the transfer
//!   (LIMB, INV, NZ). Conservation and the nonzero flag hold on every row, so with
//!   the other registers constant each one is fixed on every row; deleting the
//!   group has an attack;
//! - every other constraint has its own attack.
//!
//! Cases: an unshield and a call with change and without; transfers with one real
//! input and with every input real, so the dummy slots' root checks are reached.
//!
//! About 20 minutes for the unshield, the call and the 2 → 2 transfer, 35 for the
//! 8 → 8, in release: `#[ignore]`d, run by `necessity.yml` when an AIR changes.

use std::ops::RangeInclusive;

use orbinum_air::transfer::{Shape, TransferAir};
use orbinum_air::unshield::{Kind, UnshieldAir, UnshieldWitness, MIN_ROWS};
use orbinum_primitives::F;
use p3_matrix::dense::RowMajorMatrix;

use crate::e2e_support::call::called;
use crate::e2e_support::necessity::{necessity, Outcome};
use crate::support::transfer::{honest, witness};
use crate::support::unshield::witness as unshield_witness;

const UNREAD: RangeInclusive<usize> = 220..=231;
const SPEND_REGISTERS: RangeInclusive<usize> = 268..=283;
const TRANSFER_REGISTERS: RangeInclusive<usize> = 268..=274;

fn expected(registers: RangeInclusive<usize>) -> Outcome {
    Outcome {
        dead: vec![],
        unread: UNREAD.collect(),
        unwitnessed: registers.collect(),
        groups: vec![true],
    }
}

fn spend_trace(w: &UnshieldWitness) -> (RowMajorMatrix<F>, Vec<F>) {
    let r = w.raw().unwrap();
    (r.trace(MIN_ROWS), r.public_values())
}

fn transfer(shape: Shape, cases: &[(&[u128], &[u128])]) {
    let rows = shape.rows();
    let traces = cases
        .iter()
        .map(|(ins, outs)| {
            let (r, pv) = honest(&witness(shape, ins, outs, 0));
            (r.trace(rows), pv)
        })
        .collect();
    let air = TransferAir::with_rows(shape, rows);
    let outcome = necessity(&air, traces, &[TRANSFER_REGISTERS]);
    assert_eq!(outcome, expected(TRANSFER_REGISTERS), "{shape:?}");
}

#[test]
#[ignore]
fn unshield() {
    let traces = vec![
        spend_trace(&unshield_witness(1000, 300, 7)),
        spend_trace(&unshield_witness(1000, 993, 7)),
    ];
    let outcome = necessity(
        &UnshieldAir::with_rows(MIN_ROWS),
        traces,
        &[SPEND_REGISTERS],
    );
    assert_eq!(outcome, expected(SPEND_REGISTERS));
}

#[test]
#[ignore]
fn call() {
    let traces = vec![
        spend_trace(&called(300, 7, 3)),
        spend_trace(&called(993, 7, 3)),
    ];
    let outcome = necessity(
        &UnshieldAir::of(Kind::Call, MIN_ROWS),
        traces,
        &[SPEND_REGISTERS],
    );
    assert_eq!(outcome, expected(SPEND_REGISTERS));
}

#[test]
#[ignore]
fn transfer_n2() {
    transfer(Shape::N2, &[(&[100], &[60, 40]), (&[70, 30], &[100])]);
}

#[test]
#[ignore]
fn transfer_n4() {
    transfer(
        Shape::N4,
        &[
            (&[100, 50, 25], &[90, 60, 20, 5]),
            (&[40, 30, 20, 10], &[100]),
        ],
    );
}

#[test]
#[ignore]
fn transfer_n8() {
    transfer(
        Shape::N8,
        &[
            (&[100, 50, 25, 10, 5], &[90, 60, 20, 10, 5, 3, 2]),
            (&[80, 70, 60, 50, 40, 30, 20, 10], &[360]),
        ],
    );
}
