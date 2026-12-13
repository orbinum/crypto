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
//! moved with it.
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
            len: 171_349,
            proof: "4351dd4a25516ee31bd4d7390853e10f0472d3865676d08604481269aab76386",
            statement: "6ef0ea18d9f859f9d19e56acaf233e08502633861d47fed61b28e3d5131cd545",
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
            len: 170_208,
            proof: "7ab2138243cc153ed898af61cb606731ecdca94598b22ce7b2346d06b5f736fc",
            statement: "4df1623ffd359fc25911a5bd390fe2f8a089d41f03567cd7677e65ed32fd55fd",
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
                len: 173_192,
                proof: "b13d80c8ec26a778312205012f1e2c4f0123ceacab2d0c5f0c1b190bf3f1d452",
                statement: "3687ea24f7eb8031d8c583d68c276f8321135aff88888d079711d66ece38f832",
            },
        ),
        (
            "transfer_of(N2)",
            samples::transfer_of(transfer::Shape::N2),
            Pin {
                len: 176_731,
                proof: "a3d40a58b45eed7f3e894dabc88439493cc21513df083bebff2ae252d31f7555",
                statement: "fe64660dc2830db49d582009ddb559cd4b5a5d8224300788f22e9c73eeec3973",
            },
        ),
        (
            "transfer_of(N4)",
            samples::transfer_of(transfer::Shape::N4),
            Pin {
                len: 200_961,
                proof: "3af6b12d6f5b0d2929546e2685a6dbd931c4510c4964367506e511bb1960911b",
                statement: "ba0f94cdbf8522901858ab34f155c047ede6864e3626b53e0b0f06708f398aed",
            },
        ),
        (
            "transfer_of(N8)",
            samples::transfer_of(transfer::Shape::N8),
            Pin {
                len: 219_731,
                proof: "ed17739234f674c5819477d1806faaa4374037a3d89620dcdba220feae3ee4d5",
                statement: "9148fb69a11914a81cd3ac35c4fba0e2c946a28e169c957280d732db27fccf0a",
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
