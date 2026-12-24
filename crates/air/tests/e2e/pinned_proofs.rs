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
            len: 174_772,
            proof: "9ae9562f4a04c290480081ed53bca454b8008eec5670c383488738dfdfc3c2e1",
            statement: "e059863bfd2e185e274de4109ede3d9286430bc08878a8452e46bec65732f074",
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
            len: 176_338,
            proof: "64a3113ede2321ab8bf1d31ec3dac90119e304cc8f416d048b221b346e6a6bd5",
            statement: "e9a9cc56746454d1ee1d2ffc6898eef6f7fcae0196e3b6b23bb972a8e0916a21",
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
                len: 177_431,
                proof: "5174f76050607e1368bcc1b32e4da92c14cf9306d5f5004411be97dceef1ce37",
                statement: "8fee470a1b80e98ba7633b028c401ca4e70e022866843bce7876716aac3152de",
            },
        ),
        (
            "transfer_of(N2)",
            samples::transfer_of(transfer::Shape::N2),
            Pin {
                len: 179_158,
                proof: "d7a553b2e4113ee7a5fa92fcc0e894fa1ea82dce2083010615a25d3a059b2f54",
                statement: "7c264dd744d7bb5974072d35aafbc000aad3f5fec64178519ed1069f3154cc07",
            },
        ),
        (
            "transfer_of(N4)",
            samples::transfer_of(transfer::Shape::N4),
            Pin {
                len: 207_014,
                proof: "dec8386fbb4aea6a28fe37bb4c00e56c31f3bdeda68426e5b59fb5db09e7ecf0",
                statement: "b374a8afc065919b0db35b079d3022bc2a2a076e2ed75978e2b7af530242d125",
            },
        ),
        (
            "transfer_of(N8)",
            samples::transfer_of(transfer::Shape::N8),
            Pin {
                len: 222_948,
                proof: "4804f221e4dda56792a27065f83360d09fb4eb71b2433874a055d52a7d5892d3",
                statement: "c31e8afdd8e90893061582f237b956fee197afd987185f7395b1437a89dfbef5",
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
