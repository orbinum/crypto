//! The nullifier key in both spend AIRs: `nk = C(tag(NK), SK)` and
//! `nf = C(C([NF, POS, TREE, 0…], CM), NK)`. Each attack rewrites an honest trace consistently,
//! every permutation recomputed from its new input, so the failure comes from the guard
//! under test; `splice` with the honest key is the control that the rewrite alone
//! breaks nothing.
//!
//! `the_unshield_nullifier_derives_from_the_nullifier_key`: the honest trace's NK row
//! outputs `note::nullifier_key(sk)` and the nullifier is `note::nullifier` under it.
//!
//! `rejects_an_unshield_nullifier_key_not_of_the_spending_key`: NK holds another key on
//! every row and the nullifier follows it: the NK row's output check refuses it.
//!
//! `rejects_an_unshield_nullifier_key_row_of_another_key`: the NK row hashes another
//! spending key and NK follows: the constant SK register refuses it.
//!
//! `rejects_an_unshield_nullifier_key_under_another_tag`: the NK row hashes the
//! spending key under the view or the owner tag, so a view key or an owner would
//! stand for the nullifier key: the tag check refuses both.
//!
//! `rejects_an_unshield_nullifier_under_the_spending_key`: the nullifier computed
//! from `sk`, not `nk`: the right-half check refuses it.
//!
//! `rejects_a_transfer_nullifier_key_not_of_the_spending_key`,
//! `rejects_a_transfer_nullifier_key_row_of_another_key`,
//! `rejects_a_transfer_nullifier_under_the_spending_key`: the same per input of a
//! transfer, a real input and a dummy alike, on every shape.
//!
//! `put`: permutation `p`'s two rows of a trace of `width` columns recomputed from
//! `input`. `fill`: 12 columns from `col` on `rows`. `nf_input`: the nullifier
//! row's input for a commitment at a position and a right half. `splice`: an unshield trace whose NK
//! row has `nk_input`, NK and the nullifier following it, and the public values with
//! that nullifier. `splice_transfer`: the same for input `i` of a transfer.

use orbinum_air::common::{concat, nullifier_block, p2_trace, tag_block, P2, WIDTH};
use orbinum_air::transfer::{self, RawTransfer, Shape, TransferAir, INPUT_PERMS};
use orbinum_air::unshield::{self, RawUnshield, UnshieldAir, MIN_ROWS, NUM_COLS, PV_NF};
use orbinum_primitives::{merkle, note, tags, Digest, Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_air::check_all_constraints;
use p3_matrix::dense::RowMajorMatrix;

use crate::e2e_support::call::{output_of, plain};
use crate::support::digest;
use crate::support::transfer::{honest, witness};

fn put(trace: &mut RowMajorMatrix<F>, width: usize, p: usize, input: [F; WIDTH]) {
    let rows = p2_trace(vec![input]);
    for half in 0..2 {
        let row = 2 * p + half;
        trace.values[row * width..row * width + P2]
            .copy_from_slice(&rows.values[half * P2..(half + 1) * P2]);
    }
}

fn fill(
    trace: &mut RowMajorMatrix<F>,
    width: usize,
    col: usize,
    rows: core::ops::Range<usize>,
    v: &Digest,
) {
    for row in rows {
        trace.values[row * width + col..row * width + col + DIGEST].copy_from_slice(v);
    }
}

fn nf_input(cm: &Digest, position: u32, tree: u32, right: &Digest) -> [F; WIDTH] {
    let h = Hasher::new();
    concat(&h.compress(&nullifier_block(position, tree), cm), right)
}

fn splice(
    raw: &RawUnshield,
    nk_input: [F; WIDTH],
    nk: &Digest,
    right: &Digest,
) -> (RowMajorMatrix<F>, Vec<F>) {
    let h = Hasher::new();
    let mut trace = raw.trace(MIN_ROWS);
    put(&mut trace, NUM_COLS, unshield::R_NK, nk_input);
    fill(&mut trace, NUM_COLS, unshield::NK, 0..MIN_ROWS, nk);
    let input = nf_input(
        &raw.commitment(&h),
        merkle::position(&raw.path),
        raw.tree,
        right,
    );
    put(&mut trace, NUM_COLS, unshield::R_NF_OUT, input);
    let mut pv = raw.public_values();
    pv[PV_NF..PV_NF + DIGEST].copy_from_slice(&output_of(input));
    (trace, pv)
}

fn unshield_ok(trace: &RowMajorMatrix<F>, pv: &[F]) -> bool {
    check_all_constraints(&UnshieldAir::with_rows(MIN_ROWS), trace, pv, None).is_ok()
}

fn raw_unshield() -> RawUnshield {
    plain(600, 10).raw().unwrap()
}

#[test]
fn the_unshield_nullifier_derives_from_the_nullifier_key() {
    let h = Hasher::new();
    let raw = raw_unshield();
    let nk = note::nullifier_key(&h, &raw.sk);
    let trace = raw.trace(MIN_ROWS);
    assert_eq!(unshield::row_output(&trace, unshield::R_NK)[..DIGEST], nk);
    let pv = raw.public_values();
    assert_eq!(
        pv[PV_NF..PV_NF + DIGEST],
        note::nullifier(
            &h,
            &raw.commitment(&h),
            raw.tree,
            merkle::position(&raw.path),
            &nk
        )
    );
    assert!(unshield_ok(&trace, &pv));
    let (trace, pv) = splice(
        &raw,
        concat(&tag_block(tags::NULLIFIER_KEY), &raw.sk),
        &nk,
        &nk,
    );
    assert!(unshield_ok(&trace, &pv), "the control splice");
}

#[test]
fn rejects_an_unshield_nullifier_key_not_of_the_spending_key() {
    let raw = raw_unshield();
    let forged = digest(99);
    let (trace, pv) = splice(
        &raw,
        concat(&tag_block(tags::NULLIFIER_KEY), &raw.sk),
        &forged,
        &forged,
    );
    assert!(!unshield_ok(&trace, &pv));
}

#[test]
fn rejects_an_unshield_nullifier_key_row_of_another_key() {
    let h = Hasher::new();
    let raw = raw_unshield();
    let other = digest(99);
    let nk = note::nullifier_key(&h, &other);
    let (trace, pv) = splice(
        &raw,
        concat(&tag_block(tags::NULLIFIER_KEY), &other),
        &nk,
        &nk,
    );
    assert!(!unshield_ok(&trace, &pv));
}

#[test]
fn rejects_an_unshield_nullifier_key_under_another_tag() {
    let raw = raw_unshield();
    for tag in [tags::VIEW, tags::OWNER, tags::NULLIFIER] {
        let input = concat(&tag_block(tag), &raw.sk);
        let nk = output_of(input);
        let (trace, pv) = splice(&raw, input, &nk, &nk);
        assert!(!unshield_ok(&trace, &pv), "tag {tag}");
    }
}

#[test]
fn rejects_an_unshield_nullifier_under_the_spending_key() {
    let h = Hasher::new();
    let raw = raw_unshield();
    let nk = note::nullifier_key(&h, &raw.sk);
    let (trace, pv) = splice(
        &raw,
        concat(&tag_block(tags::NULLIFIER_KEY), &raw.sk),
        &nk,
        &raw.sk,
    );
    assert!(!unshield_ok(&trace, &pv));
}

fn splice_transfer(
    raw: &RawTransfer,
    i: usize,
    nk_input: [F; WIDTH],
    nk: &Digest,
    right: &Digest,
) -> (RowMajorMatrix<F>, Vec<F>) {
    let h = Hasher::new();
    let s = raw.shape;
    let width = s.num_cols();
    let b = s.perm_in(i);
    let mut trace = raw.trace(s.rows());
    put(&mut trace, width, b + transfer::R_NK, nk_input);
    let seg = transfer::row_in(b)..transfer::row_in(b + INPUT_PERMS);
    fill(&mut trace, width, transfer::NK, seg, nk);
    let input = nf_input(
        &raw.input_commitment(&h, i),
        merkle::position(&raw.path[i]),
        raw.tree[i],
        right,
    );
    put(&mut trace, width, b + transfer::R_NF_OUT, input);
    let mut pv = raw.public_values();
    pv[s.pv_nf(i)..s.pv_nf(i) + DIGEST].copy_from_slice(&output_of(input));
    (trace, pv)
}

fn transfer_ok(s: Shape, trace: &RowMajorMatrix<F>, pv: &[F]) -> bool {
    check_all_constraints(&TransferAir::with_rows(s, s.rows()), trace, pv, None).is_ok()
}

fn each_transfer_input(attack: impl Fn(&RawTransfer, usize) -> (RowMajorMatrix<F>, Vec<F>)) {
    let h = Hasher::new();
    for shape in Shape::ALL {
        let (raw, _) = honest(&witness(shape, &[100], &[100], 0));
        for i in [0, 1] {
            let nk = note::nullifier_key(&h, &raw.sk[i]);
            let control = concat(&tag_block(tags::NULLIFIER_KEY), &raw.sk[i]);
            let (trace, pv) = splice_transfer(&raw, i, control, &nk, &nk);
            assert!(
                transfer_ok(shape, &trace, &pv),
                "control {shape:?} input {i}"
            );
            let (trace, pv) = attack(&raw, i);
            assert!(!transfer_ok(shape, &trace, &pv), "{shape:?} input {i}");
        }
    }
}

#[test]
fn rejects_a_transfer_nullifier_key_not_of_the_spending_key() {
    each_transfer_input(|raw, i| {
        let forged = digest(99);
        let input = concat(&tag_block(tags::NULLIFIER_KEY), &raw.sk[i]);
        splice_transfer(raw, i, input, &forged, &forged)
    });
}

#[test]
fn rejects_a_transfer_nullifier_key_row_of_another_key() {
    each_transfer_input(|raw, i| {
        let other = digest(99);
        let nk = note::nullifier_key(&Hasher::new(), &other);
        let input = concat(&tag_block(tags::NULLIFIER_KEY), &other);
        splice_transfer(raw, i, input, &nk, &nk)
    });
}

#[test]
fn rejects_a_transfer_nullifier_under_the_spending_key() {
    each_transfer_input(|raw, i| {
        let nk = note::nullifier_key(&Hasher::new(), &raw.sk[i]);
        let input = concat(&tag_block(tags::NULLIFIER_KEY), &raw.sk[i]);
        splice_transfer(raw, i, input, &nk, &raw.sk[i])
    });
}
