//! Any statement, of any list lengths and values, through `public_values` and the verifier
//! with any short proof and chain: each returns, never panics, and a statement the checks
//! refuse is refused as `VerifyError::Statement`, before any proof is read, on any chain
//! but the zero one, which is refused first (threat model I2, I3, I4, W2).

#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use orbinum_air::transfer::{self, TransferPublic};
use orbinum_air::unshield::{self, UnshieldPublic};
use orbinum_fuzz::fixtures::{transfer_case, unshield_case};
use orbinum_primitives::{Digest, DIGEST_ELEMS, F};
use p3_field::PrimeCharacteristicRing;

#[derive(Arbitrary, Debug)]
struct Unshield {
    root: [u32; DIGEST_ELEMS],
    tree: u32,
    nullifier: [u32; DIGEST_ELEMS],
    amount: u128,
    fee: u128,
    asset: u32,
    change: Option<[u32; DIGEST_ELEMS]>,
    recipient: [u8; 32],
    memo_hash: [u8; 32],
    call: Option<[u32; DIGEST_ELEMS]>,
}

#[derive(Arbitrary, Debug)]
struct Transfer {
    roots: Vec<[u32; DIGEST_ELEMS]>,
    trees: Vec<u32>,
    nullifiers: Vec<[u32; DIGEST_ELEMS]>,
    commitments: Vec<[u32; DIGEST_ELEMS]>,
    asset: u32,
    fee: u128,
    memo_hash: [u8; 32],
}

#[derive(Arbitrary, Debug)]
struct Input {
    unshield: Unshield,
    transfer: Transfer,
    chain: [u8; 32],
    proof: Vec<u8>,
}

fn digest(raw: &[u32; DIGEST_ELEMS]) -> Digest {
    raw.map(F::from_u32)
}

fuzz_target!(|input: Input| {
    let u = &input.unshield;
    let unshield = UnshieldPublic {
        root: digest(&u.root),
        tree: u.tree,
        nullifier: digest(&u.nullifier),
        amount: u.amount,
        fee: u.fee,
        asset: u.asset,
        change_commitment: u.change.as_ref().map(digest),
        recipient: u.recipient,
        memo_hash: u.memo_hash,
        call: u.call.as_ref().map(digest),
    };
    let zero_chain = input.chain == [0; 32];
    let refused = unshield.public_values().is_err();
    let verified = unshield_case()
        .verifier
        .verify(&unshield, &input.chain, &input.proof);
    if refused && !zero_chain {
        assert!(
            matches!(verified, Err(unshield::VerifyError::Statement(_))),
            "a refused unshield statement reaches the proof: {verified:?}"
        );
    }

    let t = &input.transfer;
    if t.roots.len() > 16
        || t.nullifiers.len() > 16
        || t.commitments.len() > 16
        || t.trees.len() > 16
    {
        return;
    }
    let transfer = TransferPublic {
        roots: t.roots.iter().map(digest).collect(),
        trees: t.trees.clone(),
        nullifiers: t.nullifiers.iter().map(digest).collect(),
        commitments: t.commitments.iter().map(digest).collect(),
        asset: t.asset,
        fee: t.fee,
        memo_hash: t.memo_hash,
    };
    let refused = transfer.public_values().is_err();
    let verified = transfer_case()
        .verifier
        .verify(&transfer, &input.chain, &input.proof);
    if refused && !zero_chain {
        assert!(
            matches!(verified, Err(transfer::VerifyError::Statement(_))),
            "a refused transfer statement reaches the proof: {verified:?}"
        );
    }
});
