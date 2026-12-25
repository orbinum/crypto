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
            len: 165_098,
            proof: "25d7d19ab6d1949fc4cd664f36a47942cdf387a97146bfac574d7cc14db5b6a0",
            statement: "94bb577c2b58f32527baeb7f81f3fb41a08486639b5732d85341d3ad55961467",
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
            len: 161_785,
            proof: "4c33222fa417019d0cf5dd327fa42a51d681eebedabe78168c09f2eb19a4a16d",
            statement: "52553be666fccaef1b8b783d7839578b911d54d129f3f2596e91a33a95695ea0",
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
                len: 167_218,
                proof: "9a0a9570479838a89cda51e782d31042d061fee010a87e08b495fe891e8f394b",
                statement: "62f9303bb33666d806c5229de4a7117660bae42f70b334a956a6b4cff1b35d01",
            },
        ),
        (
            "transfer_of(N2)",
            samples::transfer_of(transfer::Shape::N2),
            Pin {
                len: 164_818,
                proof: "2b26fce316d61aabd343f6a9b2781af4625e36f862b743364e2a417d29a0f8d1",
                statement: "e2dfbd4ff602f03e1a69235a3661c1a1d5702540a325661241bc53feda5aff9a",
            },
        ),
        (
            "transfer_of(N4)",
            samples::transfer_of(transfer::Shape::N4),
            Pin {
                len: 186_630,
                proof: "1f6aaca8c8c6a1630a0374f2b9f749ce5567a9cfe7a1683673d46a22e2912340",
                statement: "85bf604b41b7b245d6120f48d24bf075003bc5c8938a76cbeec512e499fa0e1d",
            },
        ),
        (
            "transfer_of(N8)",
            samples::transfer_of(transfer::Shape::N8),
            Pin {
                len: 206_935,
                proof: "a93a9eed8666d9f854cb1dbcf507d164755f4ea8810daf1289dd4884e41a9366",
                statement: "541544e5b7dc19fbf60c24543b23eec46a691e4427661221a368cda3c787ddfc",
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
