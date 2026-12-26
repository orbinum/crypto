//! The SMT check, every AIR: its constraints, unrolled over every row of a
//! production-height trace (`../support/e2e/smt`), imply its specification for every
//! trace, not only the tested ones. cvc5 finds no counterexample to any claim.
//!
//! The permutation is left free, so each claim is what the AIR makes of the hashes'
//! inputs and outputs. That the permutation constraints compute Poseidon1 is the
//! permutation's own test (`common::permutation`).
//!
//! Claims, per spent note:
//! - owner: the owner row hashes `tag(OWNER) ‖ SK`;
//! - note: the note hashes `[NOTE, limbs, asset, 0…]` and the hidden owner, to CM;
//! - merkle: each level's bit is 0 or 1 and orders the node and its sibling, from CM
//!   to the public root (in a transfer, when the input's value is not zero);
//! - nullifier key: the nullifier key row hashes `tag(NK) ‖ SK`, to NK;
//! - nullifier: the nullifier hashes `[NF, POS, tree, 0…] ‖ CM`, then NK, to the public
//!   nullifier, POS the sum of `2^l` over the levels whose bit is 1;
//! - range: each limb is below 2^26, the top limb below 2^24.
//!
//! And per statement: conservation over the integers (the spent values equal the
//! amount, the fee and the change or outputs, no carry wrapping modulo p); the
//! unshield's change commitment is the computed one when there is change, zero
//! without; a call spend's call digest; a transfer output's commitment.
//!
//! Assumed: the public value and fee limbs are below 2^26 (2^24 the top one): the
//! verifier builds them from a `u128`. Controls: honest traces (the necessity cases)
//! satisfy every hypothesis, so the encoding rules out no trace the AIR accepts; a
//! position of 2^19 or more and a note of 2^127 or more stay possible.
//!
//! cvc5 must be installed (`CVC5`, or on the path): `#[ignore]`d, run by `smt.yml`.

use orbinum_air::common::OUT;
use orbinum_air::transfer::{self, Shape};
use orbinum_air::unshield::UnshieldWitness;
use orbinum_air::unshield::{self, Kind};
use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::value::{LIMBS, LIMB_BITS, TOP_LIMB_BITS};
use orbinum_primitives::{tags, DIGEST_ELEMS as DIGEST, F};
use p3_air::{Air, BaseAir, SymbolicAirBuilder};
use p3_matrix::dense::RowMajorMatrix;

use crate::e2e_support::call::called;
use crate::e2e_support::smt::{encode, unroll, Claims, Encoded, Expr, Var};
use crate::support::transfer::{honest, witness};
use crate::support::unshield::witness as unshield_witness;

fn n(v: u32) -> Expr {
    Expr::num(v as i128)
}

fn regs(c: &Claims, row: usize, col: usize, len: usize) -> Vec<Expr> {
    (0..len).map(|k| c.cell(row, col + k)).collect()
}

fn pvs(c: &Claims, at: usize, len: usize) -> Vec<Expr> {
    (0..len).map(|k| c.pv(at + k)).collect()
}

fn lanes(c: &Claims, row: usize, from: usize, len: usize) -> Vec<Expr> {
    regs(c, row, from, len)
}

fn output(c: &Claims, row: usize) -> Vec<Expr> {
    regs(c, row, OUT, DIGEST)
}

fn same(a: Vec<Expr>, b: Vec<Expr>) -> Expr {
    assert_eq!(a.len(), b.len());
    Expr::and(a.iter().zip(&b).map(|(x, y)| x.eq(y)))
}

fn tagged(c: &Claims, row: usize, tag: u32, sk: Vec<Expr>) -> Expr {
    let mut left = vec![n(tag)];
    left.extend((1..DIGEST).map(|_| n(0)));
    Expr::and([
        same(lanes(c, row, 0, DIGEST), left),
        same(lanes(c, row, DIGEST, DIGEST), sk),
    ])
}

fn header(c: &Claims, row: usize, limbs: Vec<Expr>, asset: Expr) -> Expr {
    let mut left = vec![n(tags::NOTE)];
    left.extend(limbs);
    left.push(asset);
    left.extend((LIMBS + 2..DIGEST).map(|_| n(0)));
    same(lanes(c, row, 0, DIGEST), left)
}

fn in_range(limbs: &[Expr]) -> Expr {
    Expr::and(limbs.iter().enumerate().map(|(k, l)| {
        let bits = if k == LIMBS - 1 {
            TOP_LIMB_BITS
        } else {
            LIMB_BITS
        };
        l.lt(&Expr::num(1i128 << bits))
    }))
}

fn is_zero(limbs: &[Expr]) -> Expr {
    Expr::limbs(limbs.to_vec()).eq(&Expr::num(0))
}

fn bit_of(c: &Claims, leaf: usize, l: usize, bit: usize) -> Expr {
    c.cell(2 * (leaf + l + 1), bit)
}

fn merkle(c: &Claims, leaf: usize, bit: usize, sib: usize) -> Expr {
    Expr::and((0..TREE_DEPTH).map(|l| {
        let r = 2 * (leaf + l) + 1;
        let b = bit_of(c, leaf, l, bit);
        let cur = output(c, r);
        let s = regs(c, r + 1, sib, DIGEST);
        let mut straight = cur.clone();
        straight.extend(s.clone());
        let mut swapped = s;
        swapped.extend(cur);
        let input = lanes(c, r + 1, 0, 2 * DIGEST);
        Expr::and([
            Expr::or([b.eq(&n(0)), b.eq(&n(1))]),
            b.eq(&n(0)).implies(&same(input.clone(), straight)),
            b.eq(&n(1)).implies(&same(input, swapped)),
        ])
    }))
}

fn position(c: &Claims, leaf: usize, bit: usize) -> Expr {
    Expr::sum((0..TREE_DEPTH).map(|l| (1i128 << l, bit_of(c, leaf, l, bit))))
}

fn nullifier(c: &Claims, first: usize, pos: Expr, tree: Expr, cm: Vec<Expr>) -> Expr {
    let mut left = vec![n(tags::NULLIFIER), pos, tree];
    left.extend((3..DIGEST).map(|_| n(0)));
    Expr::and([
        same(lanes(c, first, 0, DIGEST), left),
        same(lanes(c, first, DIGEST, DIGEST), cm),
    ])
}

fn encoded<A>(air: &A, rows: usize) -> Encoded
where
    A: BaseAir<F> + Air<SymbolicAirBuilder<F>>,
{
    let (instances, left_out) = unroll(air, rows);
    let e = encode(instances);
    eprintln!(
        "{left_out} permutation constraints left free; {} rows: {} exact, {} weakened",
        rows, e.exact, e.weakened
    );
    assert!(e.dropped.is_empty(), "not encoded: {:?}", e.dropped);
    e
}

fn trace_of(c: &mut Claims, name: String, trace: RowMajorMatrix<F>, pv: Vec<F>) {
    let width = trace.width;
    c.honest(name, |v| match v {
        Var::Cell { row, col } => trace.values[row * width + col],
        Var::Pv(i) => pv[i],
    });
}

fn check(c: &Claims) {
    let verdicts = c.run();
    for v in &verdicts {
        eprintln!(
            "{:<40} {:>7} ({} hypotheses, {:.1} s)",
            v.name,
            v.answer,
            v.hypotheses,
            v.time.as_secs_f64()
        );
    }
    let wrong: Vec<_> = verdicts.iter().filter(|v| v.answer != v.expected).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn controls(c: &mut Claims, pos: Expr, note: Vec<Expr>) {
    c.control(
        "a leaf at 2^19 or above is possible",
        pos.lt(&Expr::num(1i128 << 19)),
    );
    c.control(
        "a note of 2^127 or more is possible",
        Expr::limbs(note).lt(&Expr::num(1i128 << 127)),
    );
}

fn spend_spec(kind: Kind, witnesses: &[UnshieldWitness]) {
    use unshield::*;
    let air = UnshieldAir::of(kind, TRACE_ROWS);
    let e = encoded(&air, TRACE_ROWS);
    let mut c = Claims::new(&e);
    for (i, w) in witnesses.iter().enumerate() {
        let r = w.raw().unwrap();
        trace_of(
            &mut c,
            format!("honest trace {i}"),
            r.trace(TRACE_ROWS),
            r.public_values(),
        );
    }
    let reg = |c: &Claims, col: usize, len: usize| regs(c, 0, col, len);
    let (note, change) = (reg(&c, NOTE, LIMBS), reg(&c, CHANGE, LIMBS));
    let (amount, fee) = (pvs(&c, PV_AMOUNT, LIMBS), pvs(&c, PV_FEE, LIMBS));
    c.assume(in_range(&amount));
    c.assume(in_range(&fee));
    let asset = c.pv(PV_ASSET);
    let pos = position(&c, R_CM, BIT);

    let owner = tagged(&c, row_in(R_OWNER), tags::OWNER, reg(&c, SK, DIGEST));
    c.claim("owner", owner);
    let hidden = same(
        lanes(&c, row_in(R_HIDDEN), 0, DIGEST),
        output(&c, row_out(R_OWNER)),
    );
    let note_claim = Expr::and([
        hidden,
        header(&c, row_in(R_CM), note.clone(), asset.clone()),
        same(
            lanes(&c, row_in(R_CM), DIGEST, DIGEST),
            output(&c, row_out(R_HIDDEN)),
        ),
        same(output(&c, row_out(R_CM)), reg(&c, CM, DIGEST)),
    ]);
    c.claim("note", note_claim);
    let m = Expr::and([
        merkle(&c, R_CM, BIT, SIB),
        same(output(&c, row_out(R_ROOT)), pvs(&c, PV_ROOT, DIGEST)),
    ]);
    c.claim("merkle", m);
    let nk = Expr::and([
        tagged(&c, row_in(R_NK), tags::NULLIFIER_KEY, reg(&c, SK, DIGEST)),
        same(output(&c, row_out(R_NK)), reg(&c, NK, DIGEST)),
    ]);
    c.claim("nullifier key", nk);
    let nf = Expr::and([
        nullifier(
            &c,
            row_in(R_NF_IN),
            pos.clone(),
            c.pv(PV_TREE),
            reg(&c, CM, DIGEST),
        ),
        same(
            lanes(&c, row_in(R_NF_OUT), 0, DIGEST),
            output(&c, row_out(R_NF_IN)),
        ),
        same(
            lanes(&c, row_in(R_NF_OUT), DIGEST, DIGEST),
            reg(&c, NK, DIGEST),
        ),
        same(output(&c, row_out(R_NF_OUT)), pvs(&c, PV_NF, DIGEST)),
    ]);
    c.claim("nullifier", nf);
    c.claim("range", Expr::and([in_range(&note), in_range(&change)]));
    let spent = Expr::limbs(note.clone());
    let paid = Expr::sum([
        (1, Expr::limbs(amount)),
        (1, Expr::limbs(fee)),
        (1, Expr::limbs(change.clone())),
    ]);
    c.claim("conservation", spent.eq(&paid));
    let change_cm = pvs(&c, PV_CHANGE_CM, DIGEST);
    let ch = Expr::and([
        header(&c, row_in(R_CHANGE_OUT), change.clone(), asset),
        is_zero(&change).implies(&same(
            change_cm.clone(),
            (0..DIGEST).map(|_| n(0)).collect(),
        )),
        is_zero(&change)
            .not()
            .implies(&same(output(&c, row_out(R_CHANGE_OUT)), change_cm)),
    ]);
    c.claim("change", ch);
    if kind == Kind::Call {
        let mut right = vec![n(tags::CALL), c.cell(row_in(R_CALL), DIGEST + 1)];
        right.extend((2..DIGEST).map(|_| n(0)));
        let call = Expr::and([
            tagged(&c, row_in(R_VIEW), tags::VIEW, reg(&c, SK, DIGEST)),
            same(
                lanes(&c, row_in(R_CALL), 0, DIGEST),
                output(&c, row_out(R_VIEW)),
            ),
            same(lanes(&c, row_in(R_CALL), DIGEST, DIGEST), right),
            same(output(&c, row_out(R_CALL)), pvs(&c, PV_CALL, DIGEST)),
        ]);
        c.claim("call", call);
    }
    controls(&mut c, pos, note);
    check(&c);
}

fn transfer_spec(s: Shape, cases: &[(&[u128], &[u128])]) {
    use transfer::*;
    let air = TransferAir::new(s);
    let e = encoded(&air, s.rows());
    let mut c = Claims::new(&e);
    for (i, (ins, outs)) in cases.iter().enumerate() {
        let (r, pv) = honest(&witness(s, ins, outs, 0));
        trace_of(&mut c, format!("honest trace {i}"), r.trace(s.rows()), pv);
    }
    let fee = pvs(&c, s.pv_fee(), LIMBS);
    c.assume(in_range(&fee));
    let asset = c.pv(s.pv_asset());
    let mut spent = vec![];
    let mut paid = vec![(1, Expr::limbs(fee))];
    let mut first = None;
    for i in 0..s.notes() {
        let b = s.perm_in(i);
        let start = row_in(b);
        let reg = |c: &Claims, col: usize, len: usize| regs(c, start, col, len);
        let limbs = reg(&c, LIMB, LIMBS);
        let pos = position(&c, b + R_CM, s.bit());
        first.get_or_insert((pos.clone(), limbs.clone()));
        spent.push((1, Expr::limbs(limbs.clone())));

        let owner = tagged(&c, row_in(b + R_OWNER), tags::OWNER, reg(&c, SK, DIGEST));
        c.claim(format!("input {i}: owner"), owner);
        let note = Expr::and([
            same(
                lanes(&c, row_in(b + R_HIDDEN), 0, DIGEST),
                output(&c, row_out(b + R_OWNER)),
            ),
            header(&c, row_in(b + R_CM), limbs.clone(), asset.clone()),
            same(
                lanes(&c, row_in(b + R_CM), DIGEST, DIGEST),
                output(&c, row_out(b + R_HIDDEN)),
            ),
            same(output(&c, row_out(b + R_CM)), reg(&c, CM, DIGEST)),
        ]);
        c.claim(format!("input {i}: note"), note);
        let root = same(
            output(&c, row_out(b + R_ROOT)),
            pvs(&c, s.pv_root(i), DIGEST),
        );
        let m = Expr::and([
            merkle(&c, b + R_CM, s.bit(), s.sib()),
            is_zero(&limbs).not().implies(&root),
        ]);
        c.claim(format!("input {i}: merkle"), m);
        let nk = Expr::and([
            tagged(
                &c,
                row_in(b + R_NK),
                tags::NULLIFIER_KEY,
                reg(&c, SK, DIGEST),
            ),
            same(output(&c, row_out(b + R_NK)), reg(&c, NK, DIGEST)),
        ]);
        c.claim(format!("input {i}: nullifier key"), nk);
        let nf = Expr::and([
            nullifier(
                &c,
                row_in(b + R_NF_IN),
                pos,
                c.pv(s.pv_tree(i)),
                reg(&c, CM, DIGEST),
            ),
            same(
                lanes(&c, row_in(b + R_NF_OUT), 0, DIGEST),
                output(&c, row_out(b + R_NF_IN)),
            ),
            same(
                lanes(&c, row_in(b + R_NF_OUT), DIGEST, DIGEST),
                reg(&c, NK, DIGEST),
            ),
            same(
                output(&c, row_out(b + R_NF_OUT)),
                pvs(&c, s.pv_nf(i), DIGEST),
            ),
        ]);
        c.claim(format!("input {i}: nullifier"), nf);
        c.claim(format!("input {i}: range"), in_range(&limbs));
    }
    for j in 0..s.notes() {
        let b = s.perm_out(j);
        let start = row_in(b);
        let limbs = regs(&c, start, LIMB, LIMBS);
        paid.push((1, Expr::limbs(limbs.clone())));
        let out = Expr::and([
            header(&c, start, limbs.clone(), asset.clone()),
            same(output(&c, row_out(b)), pvs(&c, s.pv_cm(j), DIGEST)),
        ]);
        c.claim(format!("output {j}: commitment"), out);
        c.claim(format!("output {j}: range"), in_range(&limbs));
    }
    c.claim("conservation", Expr::sum(spent).eq(&Expr::sum(paid)));
    let (pos, note) = first.unwrap();
    controls(&mut c, pos, note);
    check(&c);
}

#[test]
#[ignore]
fn unshield() {
    spend_spec(
        Kind::Plain,
        &[
            unshield_witness(1000, 300, 7),
            unshield_witness(1000, 993, 7),
        ],
    );
}

#[test]
#[ignore]
fn call() {
    spend_spec(Kind::Call, &[called(300, 7, 3), called(993, 7, 3)]);
}

#[test]
#[ignore]
fn transfer_n2() {
    transfer_spec(Shape::N2, &[(&[100], &[60, 40]), (&[70, 30], &[100])]);
}

#[test]
#[ignore]
fn transfer_n4() {
    transfer_spec(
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
    transfer_spec(
        Shape::N8,
        &[
            (&[100, 50, 25, 10, 5], &[90, 60, 20, 10, 5, 3, 2]),
            (&[80, 70, 60, 50, 40, 30, 20, 10], &[360]),
        ],
    );
}
