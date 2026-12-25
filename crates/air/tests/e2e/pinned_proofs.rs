//! Pinned proofs: `prove` is deterministic given its witness and its 64 bytes of
//! entropy, so the node's sample witnesses (`samples`), proven with `[7; 64]` on the
//! test chain (`CHAIN`), give
//! proofs whose length and SHA3-256 are pinned here, with the SHA3-256 of each
//! statement's `Debug` form. Each proof also verifies, through `verify` and a kept
//! `Verifier`.
//!
//! The pins are the sequential prover's, the one the wallet ships (the npm package
//! builds without `parallel`). With `parallel` the prover draws its hiding randomness in
//! another order: its proofs differ from these and verify all the same, so this file
//! is not built then.
//!
//! With a STARK the AIR is the verification key: the constraints and their order,
//! the trace layout and its row schedule, the periodic columns, the public values
//! and their order, `PARAMS`, the transcript's seed (`transcript`: the AIR id, the
//! settings, the chain) and the proof's encoding all go into these bytes. A
//! change to any of them changes these digests, and proofs made before it stop
//! verifying on chain. Updating a digest here is a protocol change: it must be
//! deliberate, with a new `AIR_ID` (or shape `air_id`) and the node's verifier
//! moved with it. The proof bytes, not the statements, also follow the prover's
//! seeds (`prover_seeds`): a change there moves the proof digests only, and the
//! proofs made before it still verify.
//!
//! `ENTROPY`: the prover's entropy of every pinned proof.
//!
//! `Pin`: a proof's length, its SHA3-256 and its statement's, in hex.
//!
//! `sha3`: SHA3-256 in hex. `assert_pinned`: a proof and its statement against
//! their `Pin`.

use crate::support::CHAIN;
use orbinum_air::{samples, transfer, unshield};
use tiny_keccak::{Hasher, Sha3};

const ENTROPY: [u8; 64] = [7; 64];

struct Pin {
    len: usize,
    proof: &'static str,
    statement: &'static str,
}

fn sha3(bytes: &[u8]) -> String {
    let mut h = Sha3::v256();
    h.update(bytes);
    let mut out = [0u8; 32];
    h.finalize(&mut out);
    out.iter().map(|b| format!("{b:02x}")).collect()
}

fn assert_pinned(name: &str, statement: &impl core::fmt::Debug, proof: &[u8], pin: &Pin) {
    assert_eq!(proof.len(), pin.len, "{name}: proof length");
    assert_eq!(sha3(proof), pin.proof, "{name}: proof digest");
    assert_eq!(
        sha3(format!("{statement:?}").as_bytes()),
        pin.statement,
        "{name}: statement digest"
    );
}

#[test]
fn the_unshield_proof_is_pinned() {
    let (s, p) = unshield::prove(&samples::unshield(600, 10), &CHAIN, &ENTROPY).unwrap();
    assert_pinned(
        "unshield(600, 10)",
        &s,
        &p,
        &Pin {
            len: 163_802,
            proof: "dda05259ee4bef32a2fcdba46a3595d9d02e82f2b7516b7b4a5d499f35e3f132",
            statement: "6d1552619700a32cc2235bc8733bcc0631f6c721975057ffe6d583ab8f9b366d",
        },
    );
    unshield::verify(&s, &CHAIN, &p).unwrap();
    unshield::Verifier::new().verify(&s, &CHAIN, &p).unwrap();
}

#[test]
fn the_call_proof_is_pinned() {
    let (s, p) = unshield::prove(&samples::unshield_call(600, 10, 3), &CHAIN, &ENTROPY).unwrap();
    assert_pinned(
        "unshield_call(600, 10, 3)",
        &s,
        &p,
        &Pin {
            len: 165_866,
            proof: "89516e2011ba1fa8b0eb4c2c958762e30620c70476b7742e906dd97fb00fec2e",
            statement: "db33095629468d85cf276d8944b68fcd48dbba048f225787e32ff9685c01ca14",
        },
    );
    unshield::verify(&s, &CHAIN, &p).unwrap();
    unshield::Verifier::new().verify(&s, &CHAIN, &p).unwrap();
}

#[test]
fn the_transfer_proofs_are_pinned() {
    let verifier = transfer::Verifier::new();
    let cases = [
        (
            "transfer()",
            samples::transfer(),
            Pin {
                len: 169_570,
                proof: "49213d1510835244cbafda284610436170f1b2b2adcdca92ffa401bf791bfa98",
                statement: "7190b140149251b4d3bd527e0be201680087f74364f4222b076c17d528fcee67",
            },
        ),
        (
            "transfer_of(N2)",
            samples::transfer_of(transfer::Shape::N2),
            Pin {
                len: 165_202,
                proof: "27b5f92af3250fccc192b66d84be87f6f4e640e273916ae6a55e323d3608ee3e",
                statement: "516d9338245c12b94adf20c7a290a7777212f7a0ad062a29a0c6bda7bba4d2a0",
            },
        ),
        (
            "transfer_of(N4)",
            samples::transfer_of(transfer::Shape::N4),
            Pin {
                len: 188_071,
                proof: "ba47461971d24afa920add51bfc1ad9dc0a9ac42b5a6a9338552f71996b8e0d8",
                statement: "95bf4d7352ccbcfdc1c7ea7467cd95bdc1f0dd8be84c7fe67b96808b860c4584",
            },
        ),
        (
            "transfer_of(N8)",
            samples::transfer_of(transfer::Shape::N8),
            Pin {
                len: 202_423,
                proof: "d1f3e734a4323994687e964ddaa960691a097c52790397af09959756c215ab24",
                statement: "ff0942218a302f4d7c86228ab534f1fbecb43477450dfdb9abb008f1da21cbfb",
            },
        ),
    ];
    for (name, witness, pin) in cases {
        let (s, p) = transfer::prove(&witness, &CHAIN, &ENTROPY).unwrap();
        assert_pinned(name, &s, &p, &pin);
        transfer::verify(&s, &CHAIN, &p).unwrap();
        verifier.verify(&s, &CHAIN, &p).unwrap();
    }
}
