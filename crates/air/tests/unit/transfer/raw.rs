//! `RawTransfer`: each input's and output's commitment is the note's; with every
//! input real, `public_values` are the statement's; a dummy's are its own path's
//! root and its nullifier, at the first real input's tree, the statement's the first
//! real root and that nullifier.

use orbinum_air::transfer::Shape;
use orbinum_primitives::merkle;
use orbinum_primitives::{note, Hasher, DIGEST_ELEMS as DIGEST};

use crate::support::transfer::{full, honest, witness};

#[test]
fn commitments_are_the_notes() {
    let h = Hasher::new();
    let w = full(Shape::N2);
    let raw = w.raw().unwrap();
    for (i, x) in w.inputs.iter().enumerate() {
        let owner = note::owner(&h, &x.sk);
        assert_eq!(
            raw.input_commitment(&h, i),
            note::commitment(&h, x.value, w.asset, &owner, &x.blinding).unwrap()
        );
    }
    for (j, o) in w.outputs.iter().enumerate() {
        assert_eq!(
            raw.output_commitment(&h, j),
            note::commitment(&h, o.value, w.asset, &o.owner, &o.blinding).unwrap()
        );
    }
}

#[test]
fn with_every_input_real_they_are_the_statements() {
    for shape in Shape::ALL {
        let (raw, pv) = honest(&full(shape));
        assert_eq!(raw.public_values(), pv);
        assert_eq!(pv.len(), shape.num_pv());
    }
}

#[test]
fn a_dummy_keeps_its_own_root_and_its_nullifier() {
    let h = Hasher::new();
    let shape = Shape::N2;
    let (raw, pv) = honest(&witness(shape, &[100], &[100], 0));
    let own = raw.public_values();
    let nf = shape.pv_nf(1);
    let cm = raw.input_commitment(&h, 1);
    let nk = note::nullifier_key(&h, &raw.sk[1]);
    let position = merkle::position(&raw.path[1]);
    assert_eq!(
        raw.tree[1], raw.tree[0],
        "a dummy takes the first real input's tree"
    );
    assert_eq!(
        own[nf..nf + DIGEST],
        note::nullifier(&h, &cm, raw.tree[1], position, &nk)
    );
    assert_eq!(pv[nf..nf + DIGEST], own[nf..nf + DIGEST]);
    let root = merkle::root(&h, &raw.input_commitment(&h, 1), &raw.path[1]).unwrap();
    assert_eq!(own[shape.pv_root(1)..shape.pv_root(1) + DIGEST], root);
    assert_eq!(
        pv[shape.pv_root(1)..shape.pv_root(1) + DIGEST],
        pv[..DIGEST]
    );
}
