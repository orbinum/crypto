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
            len: 175_822,
            proof: "4e96bf6ebcf90bc1e91a99c0cd69042c766fc8185f74e9da1c6b79ccb77a9cdc",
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
            len: 173_777,
            proof: "ae371f2866373ccd23f66f5df7a0168235d2740b9786759c39e5d0d834e04b14",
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
                len: 178_437,
                proof: "77d2298d39ad8c5aafcb6926295b515ecfaa435639c24987ab0251dcc1e76b1d",
                statement: "8fee470a1b80e98ba7633b028c401ca4e70e022866843bce7876716aac3152de",
            },
        ),
        (
            "transfer_of(N2)",
            samples::transfer_of(transfer::Shape::N2),
            Pin {
                len: 176_185,
                proof: "9d7d329049292ce81e601d3facd6400753f333b6bb3214210b9baaa213cc48b8",
                statement: "7c264dd744d7bb5974072d35aafbc000aad3f5fec64178519ed1069f3154cc07",
            },
        ),
        (
            "transfer_of(N4)",
            samples::transfer_of(transfer::Shape::N4),
            Pin {
                len: 205_784,
                proof: "325621cce43d76202aa07bdf574235183f058421534849520ad5ab153fa29974",
                statement: "b374a8afc065919b0db35b079d3022bc2a2a076e2ed75978e2b7af530242d125",
            },
        ),
        (
            "transfer_of(N8)",
            samples::transfer_of(transfer::Shape::N8),
            Pin {
                len: 216_995,
                proof: "e596c750eb3a78e5f08a38dc406c69d0dbf65a92b1bbe0f3d21fc9d1a763a072",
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
