//! An honest proof against a changed statement or chain: any change to a public value, the
//! chain id or the statement's kind makes it fail. Recipient and memo hash are bound only
//! through the transcript, so this is their test against a live proof (threat model W1, I5a,
//! I13).

#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use orbinum_air::{transfer::TransferPublic, unshield::UnshieldPublic};
use orbinum_fuzz::fixtures::{transfer_case, unshield_case, CHAIN};
use orbinum_primitives::{Digest, DIGEST_ELEMS, F};
use p3_field::PrimeCharacteristicRing;

#[derive(Arbitrary, Debug)]
enum Edit {
    Chain(u8, u8),
    Root(u8, u8, u32),
    Tree(u8, u32),
    Nullifier(u8, u8, u32),
    Commitment(u8, u8, u32),
    Amount(u128),
    Fee(u128),
    Asset(u32),
    ChangeOutput(Option<(u8, u32)>),
    Recipient(u8, u8),
    MemoHash(u8, u8),
    Call(Option<(u8, u32)>),
}

#[derive(Arbitrary, Debug)]
struct Input {
    which: u8,
    changes: Vec<Edit>,
}

fn set(d: &mut Digest, at: u8, v: u32) {
    d[usize::from(at) % DIGEST_ELEMS] = F::from_u32(v);
}

fn changed_unshield(
    mut s: UnshieldPublic,
    chain: &mut [u8; 32],
    changes: &[Edit],
) -> UnshieldPublic {
    for c in changes {
        match *c {
            Edit::Chain(at, v) => chain[usize::from(at) % 32] = v,
            Edit::Root(_, at, v) => set(&mut s.root, at, v),
            Edit::Tree(_, v) => s.tree = v,
            Edit::Nullifier(_, at, v) => set(&mut s.nullifier, at, v),
            Edit::Commitment(..) => {}
            Edit::Amount(v) => s.amount = v,
            Edit::Fee(v) => s.fee = v,
            Edit::Asset(v) => s.asset = v,
            Edit::ChangeOutput(None) => s.change_commitment = None,
            Edit::ChangeOutput(Some((at, v))) => {
                let mut cm = s.change_commitment.unwrap_or([F::ZERO; DIGEST_ELEMS]);
                set(&mut cm, at, v);
                s.change_commitment = Some(cm);
            }
            Edit::Recipient(at, v) => s.recipient[usize::from(at) % 32] = v,
            Edit::MemoHash(at, v) => s.memo_hash[usize::from(at) % 32] = v,
            Edit::Call(None) => s.call = None,
            Edit::Call(Some((at, v))) => {
                let mut call = s.call.unwrap_or([F::ZERO; DIGEST_ELEMS]);
                set(&mut call, at, v);
                s.call = Some(call);
            }
        }
    }
    s
}

fn changed_transfer(
    mut s: TransferPublic,
    chain: &mut [u8; 32],
    changes: &[Edit],
) -> TransferPublic {
    let pick = |i: u8, n: usize| usize::from(i) % n;
    for c in changes {
        match *c {
            Edit::Chain(at, v) => chain[usize::from(at) % 32] = v,
            Edit::Root(i, at, v) => {
                let n = s.roots.len();
                set(&mut s.roots[pick(i, n)], at, v);
            }
            Edit::Tree(i, v) => {
                let n = s.trees.len();
                s.trees[pick(i, n)] = v;
            }
            Edit::Nullifier(i, at, v) => {
                let n = s.nullifiers.len();
                set(&mut s.nullifiers[pick(i, n)], at, v);
            }
            Edit::Commitment(i, at, v) => {
                let n = s.commitments.len();
                set(&mut s.commitments[pick(i, n)], at, v);
            }
            Edit::Fee(v) => s.fee = v,
            Edit::Asset(v) => s.asset = v,
            Edit::MemoHash(at, v) => s.memo_hash[usize::from(at) % 32] = v,
            _ => {}
        }
    }
    s
}

fuzz_target!(|input: Input| {
    if input.changes.len() > 8 {
        return;
    }
    let mut chain = CHAIN;
    match input.which % 3 {
        0 | 1 => {
            let case = unshield_case();
            let (honest, proof) = if input.which % 3 == 0 {
                &case.plain
            } else {
                &case.call
            };
            let s = changed_unshield(honest.clone(), &mut chain, &input.changes);
            if s != *honest || chain != CHAIN {
                assert!(
                    case.verifier.verify(&s, &chain, proof).is_err(),
                    "an honest proof verifies a changed unshield: {s:?}"
                );
            }
        }
        _ => {
            let case = transfer_case();
            let s = changed_transfer(case.statement.clone(), &mut chain, &input.changes);
            if s != case.statement || chain != CHAIN {
                assert!(
                    case.verifier.verify(&s, &chain, &case.proof).is_err(),
                    "an honest proof verifies a changed transfer: {s:?}"
                );
            }
        }
    }
});
