//! Pinned proofs: `prove` is deterministic given its witness and its 64 bytes of
//! entropy, so the node's sample witnesses (`samples`), proven with `[7; 64]`, give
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
//! and their order, `PARAMS` and the proof's encoding all go into these bytes. A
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
    let (s, p) = unshield::prove(&samples::unshield(600, 10), &ENTROPY).unwrap();
    assert_pinned(
        "unshield(600, 10)",
        &s,
        &p,
        &Pin {
            len: 167_417,
            proof: "79b4e0ceb25edddd2878d3a83fcf77e92461e3c5f5f14fde9bf90c8db09d51ed",
            statement: "e059863bfd2e185e274de4109ede3d9286430bc08878a8452e46bec65732f074",
        },
    );
    unshield::verify(&s, &p).unwrap();
    unshield::Verifier::new().verify(&s, &p).unwrap();
}

#[test]
fn the_call_proof_is_pinned() {
    let (s, p) = unshield::prove(&samples::unshield_call(600, 10, 3), &ENTROPY).unwrap();
    assert_pinned(
        "unshield_call(600, 10, 3)",
        &s,
        &p,
        &Pin {
            len: 178_588,
            proof: "3774d0f2a2fe573f38e01bf4b515bee59ede55a74da4abfa733e16344bd42ff3",
            statement: "e9a9cc56746454d1ee1d2ffc6898eef6f7fcae0196e3b6b23bb972a8e0916a21",
        },
    );
    unshield::verify(&s, &p).unwrap();
    unshield::Verifier::new().verify(&s, &p).unwrap();
}

#[test]
fn the_transfer_proofs_are_pinned() {
    let verifier = transfer::Verifier::new();
    let cases = [
        (
            "transfer()",
            samples::transfer(),
            Pin {
                len: 179_481,
                proof: "89cc56ca98ada0296cca0b66e977ee48b37950a7431399cf9c6cc8d32ec4804e",
                statement: "8fee470a1b80e98ba7633b028c401ca4e70e022866843bce7876716aac3152de",
            },
        ),
        (
            "transfer_of(N2)",
            samples::transfer_of(transfer::Shape::N2),
            Pin {
                len: 182_673,
                proof: "50ea582d26fc23b1fa2912103623cbb3ace85361f2987d2561889e73bba47c2d",
                statement: "7c264dd744d7bb5974072d35aafbc000aad3f5fec64178519ed1069f3154cc07",
            },
        ),
        (
            "transfer_of(N4)",
            samples::transfer_of(transfer::Shape::N4),
            Pin {
                len: 199_271,
                proof: "a206af300f99b39d11b4cdd23c52a6f98b68711096c99ef6336e6b92f615377f",
                statement: "b374a8afc065919b0db35b079d3022bc2a2a076e2ed75978e2b7af530242d125",
            },
        ),
        (
            "transfer_of(N8)",
            samples::transfer_of(transfer::Shape::N8),
            Pin {
                len: 220_839,
                proof: "ed6dabf8d6284770801d93d0d66dd6f467a7d33d5d60f6ea43c9bc2ec5d5f9e5",
                statement: "c31e8afdd8e90893061582f237b956fee197afd987185f7395b1437a89dfbef5",
            },
        ),
    ];
    for (name, witness, pin) in cases {
        let (s, p) = transfer::prove(&witness, &ENTROPY).unwrap();
        assert_pinned(name, &s, &p, &pin);
        transfer::verify(&s, &p).unwrap();
        verifier.verify(&s, &p).unwrap();
    }
}
