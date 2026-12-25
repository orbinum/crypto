//! A note's whole life: the wallet derives the owner from the spending key, hides it
//! with a blinding, the chain builds the same commitment from the hidden owner alone,
//! the commitment enters the tree, and only the spending key's nullifier key and the
//! leaf's position yield its nullifier, which survives its byte encoding. `distinct_domains_do_not_collide`: the owner and
//! the nullifier of one key never meet.

use orbinum_primitives::merkle::{self, PathStep, TREE_DEPTH};
use orbinum_primitives::{call, digest_from_bytes, digest_to_bytes, note, Hasher};

use crate::support::Rng;

#[test]
fn a_note_from_spending_key_to_nullifier() {
    let h = Hasher::new();
    let mut rng = Rng(10);
    let (sk, blinding) = (rng.digest(), rng.digest());
    let value = rng.u128();
    let asset = 7;

    let owner = note::owner(&h, &sk);
    let hidden = note::hidden_owner(&h, &owner, &blinding);
    let by_wallet = note::commitment(&h, value, asset, &owner, &blinding).unwrap();
    let by_chain = note::commitment_from_hidden(&h, value, asset, &hidden).unwrap();
    assert_eq!(by_wallet, by_chain);

    let path: Vec<PathStep> = (0..TREE_DEPTH)
        .map(|l| PathStep {
            sibling: rng.digest(),
            right: l % 3 == 0,
        })
        .collect();
    let root = merkle::root(&h, &by_chain, &path).unwrap();
    assert_ne!(root, by_chain);

    let pos = merkle::position(&path);
    let nk = note::nullifier_key(&h, &sk);
    let nf = note::nullifier(&h, &by_chain, 2, pos, &nk);
    assert_eq!(note::nullifier(&h, &by_chain, 2, pos, &nk), nf);
    assert_ne!(note::nullifier(&h, &by_chain, 2, pos + 1, &nk), nf);
    assert_ne!(note::nullifier(&h, &by_chain, 3, pos, &nk), nf);
    assert_ne!(note::nullifier(&h, &by_chain, 2, pos, &sk), nf);
    assert_ne!(note::nullifier(&h, &by_chain, 2, pos, &rng.digest()), nf);
    assert_eq!(digest_from_bytes(&digest_to_bytes(&nf)), Ok(nf));

    let all = [
        owner,
        hidden,
        by_chain,
        root,
        nk,
        nf,
        call::view_key(&h, &sk),
    ];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn distinct_domains_do_not_collide() {
    let h = Hasher::new();
    let sk = Rng(3).digest();
    let cm = note::commitment(&h, 1, 0, &note::owner(&h, &sk), &sk).unwrap();
    let nk = note::nullifier_key(&h, &sk);
    assert_ne!(note::owner(&h, &sk), nk);
    assert_ne!(note::owner(&h, &sk), note::nullifier(&h, &cm, 0, 0, &nk));
}
