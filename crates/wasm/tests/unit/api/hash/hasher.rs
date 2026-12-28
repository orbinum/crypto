//! `hasher` is built once and shared: whatever function builds it first, every call
//! after it, of that function or another, hashes as a `Hasher` built for the call.

use orbinum_primitives::{digest_from_bytes, digest_to_bytes, note, Digest, Hasher};
use orbinum_wasm::api;

use crate::support::hex48;

fn digest(hex: &str) -> Digest {
    digest_from_bytes(&hex::decode(hex).unwrap().try_into().unwrap()).unwrap()
}

fn hex(d: &Digest) -> String {
    hex::encode(digest_to_bytes(d))
}

#[test]
fn every_call_hashes_as_its_own_hasher_would() {
    for seed in 1..4u8 {
        let (sk, blinding) = (hex48(seed), hex48(seed + 10));
        for _ in 0..2 {
            let owner = api::owner(&sk).unwrap();
            assert_eq!(owner, hex(&note::owner(&Hasher::new(), &digest(&sk))));
            let commitment = api::note_commitment("5", 0, &owner, &blinding).unwrap();
            let expected =
                note::commitment(&Hasher::new(), 5, 0, &digest(&owner), &digest(&blinding))
                    .unwrap();
            assert_eq!(commitment, hex(&expected));
            let nk = api::nullifier_key(&sk).unwrap();
            assert_eq!(nk, hex(&note::nullifier_key(&Hasher::new(), &digest(&sk))));
            assert_eq!(
                api::nullifier(&commitment, 2, 3, &nk).unwrap(),
                hex(&note::nullifier(
                    &Hasher::new(),
                    &expected,
                    2,
                    3,
                    &digest(&nk)
                ))
            );
        }
    }
}
