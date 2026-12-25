//! The leaf position in both spend AIRs: the nullifier hashes `[NF, POS, 0…]`, and POS
//! is the index the Merkle bits spell, so one note at one leaf has one nullifier.
//!
//! `the_nullifier_hashes_the_position_the_path_spells`: the honest traces' POS on the
//! nullifier's first row is `merkle::position(path)`, and the public nullifier is
//! `note::nullifier` at it.
//!
//! `rejects_an_unshield_nullifier_at_another_position`,
//! `rejects_a_transfer_nullifier_at_another_position`: the nullifier rows hash another
//! position and the public nullifier follows them. With POS left alone, the nullifier
//! row's check refuses it; with POS rewritten from the nullifier key's row on, so the
//! row agrees, the recurrence refuses the jump.
//!
//! `put`: permutation `p`'s two rows of a trace of `width` columns recomputed from
//! `input`. `moved`: a trace whose nullifier rows, from permutation `nf_in`, hash
//! `position`, with POS set to it from row `from` on when given, and the public values
//! with that nullifier at `pv_nf`.

use orbinum_air::common::{concat, nullifier_block, p2_trace, P2, WIDTH};
use orbinum_air::transfer::{self, RawTransfer, Shape, TransferAir};
use orbinum_air::unshield::{self, RawUnshield, UnshieldAir, MIN_ROWS, NUM_COLS, POS, PV_NF};
use orbinum_primitives::{merkle, note, Digest, Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_air::check_all_constraints;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::e2e_support::call::{output_of, plain};
use crate::support::transfer::{honest, witness};

fn put(trace: &mut RowMajorMatrix<F>, width: usize, p: usize, input: [F; WIDTH]) {
    let rows = p2_trace(vec![input]);
    for half in 0..2 {
        let row = 2 * p + half;
        trace.values[row * width..row * width + P2]
            .copy_from_slice(&rows.values[half * P2..(half + 1) * P2]);
    }
}

#[allow(clippy::too_many_arguments)]
fn moved(
    mut trace: RowMajorMatrix<F>,
    mut pv: Vec<F>,
    width: usize,
    (pos_col, from): (usize, Option<usize>),
    nf_in: usize,
    (cm, nk): (&Digest, &Digest),
    position: u32,
    pv_nf: usize,
) -> (RowMajorMatrix<F>, Vec<F>) {
    let h = Hasher::new();
    let block = nullifier_block(position);
    put(&mut trace, width, nf_in, concat(&block, cm));
    let out = concat(&h.compress(&block, cm), nk);
    put(&mut trace, width, nf_in + 1, out);
    if let Some(from) = from {
        let rows = trace.values.len() / width;
        for row in from..rows {
            trace.values[row * width + pos_col] = F::from_u32(position);
        }
    }
    pv[pv_nf..pv_nf + DIGEST].copy_from_slice(&output_of(out));
    (trace, pv)
}

fn raw_unshield() -> RawUnshield {
    plain(600, 10).raw().unwrap()
}

fn unshield_ok(trace: &RowMajorMatrix<F>, pv: &[F]) -> bool {
    check_all_constraints(&UnshieldAir::with_rows(MIN_ROWS), trace, pv, None).is_ok()
}

fn transfer_ok(s: Shape, trace: &RowMajorMatrix<F>, pv: &[F]) -> bool {
    check_all_constraints(&TransferAir::with_rows(s, s.rows()), trace, pv, None).is_ok()
}

#[test]
fn the_nullifier_hashes_the_position_the_path_spells() {
    let h = Hasher::new();
    let raw = raw_unshield();
    let position = merkle::position(&raw.path);
    assert_ne!(position, 0);
    let trace = raw.trace(MIN_ROWS);
    let row = unshield::row_in(unshield::R_NF_IN);
    assert_eq!(trace.values[row * NUM_COLS + POS], F::from_u32(position));
    let nk = note::nullifier_key(&h, &raw.sk);
    assert_eq!(
        raw.public_values()[PV_NF..PV_NF + DIGEST],
        note::nullifier(&h, &raw.commitment(&h), position, &nk)
    );

    for shape in Shape::ALL {
        let (raw, _) = honest(&witness(shape, &[100, 50], &[150], 0));
        let trace = raw.trace(shape.rows());
        let pv = raw.public_values();
        for i in 0..2 {
            let position = merkle::position(&raw.path[i]);
            let row = transfer::row_in(shape.perm_in(i) + transfer::R_NF_IN);
            assert_eq!(
                trace.values[row * shape.num_cols() + shape.pos()],
                F::from_u32(position)
            );
            let nk = note::nullifier_key(&h, &raw.sk[i]);
            assert_eq!(
                pv[shape.pv_nf(i)..shape.pv_nf(i) + DIGEST],
                note::nullifier(&h, &raw.input_commitment(&h, i), position, &nk)
            );
        }
        assert!(transfer_ok(shape, &trace, &pv), "{shape:?}");
    }
}

#[test]
fn rejects_an_unshield_nullifier_at_another_position() {
    let h = Hasher::new();
    let raw = raw_unshield();
    let (cm, nk) = (raw.commitment(&h), note::nullifier_key(&h, &raw.sk));
    let position = merkle::position(&raw.path);
    let from = unshield::row_in(unshield::R_NK);
    let attempt = |position: u32, from: Option<usize>| {
        moved(
            raw.trace(MIN_ROWS),
            raw.public_values(),
            NUM_COLS,
            (POS, from),
            unshield::R_NF_IN,
            (&cm, &nk),
            position,
            PV_NF,
        )
    };
    let (trace, pv) = attempt(position, Some(from));
    assert!(unshield_ok(&trace, &pv), "the control");
    for other in [position + 1, position ^ 1, 0] {
        for from in [None, Some(from)] {
            let (trace, pv) = attempt(other, from);
            assert!(!unshield_ok(&trace, &pv), "{other} from {from:?}");
        }
    }
}

#[test]
fn rejects_a_transfer_nullifier_at_another_position() {
    let h = Hasher::new();
    for shape in Shape::ALL {
        let (raw, _): (RawTransfer, _) = honest(&witness(shape, &[100, 50], &[150], 0));
        for i in 0..2 {
            let b = shape.perm_in(i);
            let cm = raw.input_commitment(&h, i);
            let nk = note::nullifier_key(&h, &raw.sk[i]);
            let position = merkle::position(&raw.path[i]);
            let from = transfer::row_in(b + transfer::R_NK);
            let to = if i + 1 < shape.notes() {
                transfer::row_in(shape.perm_in(i + 1))
            } else {
                shape.rows()
            };
            let attempt = |position: u32, from: Option<usize>| {
                let (mut trace, pv) = moved(
                    raw.trace(shape.rows()),
                    raw.public_values(),
                    shape.num_cols(),
                    (shape.pos(), from),
                    b + transfer::R_NF_IN,
                    (&cm, &nk),
                    position,
                    shape.pv_nf(i),
                );
                if from.is_some() {
                    let clean = raw.trace(shape.rows());
                    let w = shape.num_cols();
                    for row in to..shape.rows() {
                        trace.values[row * w + shape.pos()] = clean.values[row * w + shape.pos()];
                    }
                }
                (trace, pv)
            };
            let (trace, pv) = attempt(position, Some(from));
            assert!(
                transfer_ok(shape, &trace, &pv),
                "control {shape:?} input {i}"
            );
            for other in [position + 1, position ^ 1] {
                for from in [None, Some(from)] {
                    let (trace, pv) = attempt(other, from);
                    assert!(
                        !transfer_ok(shape, &trace, &pv),
                        "{shape:?} input {i}: {other} from {from:?}"
                    );
                }
            }
        }
    }
}
