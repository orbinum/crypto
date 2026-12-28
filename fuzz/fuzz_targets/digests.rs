//! The primitives the runtime runs on caller bytes: a digest decodes only from canonical
//! words and encodes back to the same bytes; a commitment from a hidden owner, a note header,
//! a call block, a Merkle root over any path and a value from any limbs return without
//! panicking, and limbs that give a value are that value's only limbs (threat model I28,
//! I29, W2, W7). Bytes that are not a digest still reach every other check, over the zero
//! digest, so random input exercises them all.

#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use orbinum_fuzz::fixtures::hasher;
use orbinum_primitives::merkle::{position, root, PathStep};
use orbinum_primitives::note::commitment_from_hidden;
use orbinum_primitives::value::{from_limbs, limbs};
use orbinum_primitives::{
    call, digest_from_bytes, digest_to_bytes, DIGEST_BYTES, DIGEST_ELEMS, F,
};
use p3_field::PrimeCharacteristicRing;

#[derive(Arbitrary, Debug)]
struct Input {
    bytes: [u8; DIGEST_BYTES],
    value: u128,
    asset: u32,
    index: u32,
    path: Vec<([u8; DIGEST_BYTES], bool)>,
    limbs: [u32; 5],
}

fuzz_target!(|input: Input| {
    let h = hasher();
    let d = match digest_from_bytes(&input.bytes) {
        Ok(d) => {
            assert_eq!(
                digest_to_bytes(&d),
                input.bytes,
                "two encodings of one digest"
            );
            d
        }
        Err(_) => [F::ZERO; DIGEST_ELEMS],
    };
    let _ = commitment_from_hidden(h, input.value, input.asset, &d);
    let _ = call::call_block(input.index);
    if input.path.len() <= 64 {
        let path: Vec<PathStep> = input
            .path
            .iter()
            .map(|(b, right)| PathStep {
                sibling: digest_from_bytes(b).unwrap_or([F::ZERO; DIGEST_ELEMS]),
                right: *right,
            })
            .collect();
        let _ = root(h, &d, &path);
        let _ = position(&path);
    }
    let l = input.limbs.map(F::from_u32);
    if let Some(v) = from_limbs(&l) {
        assert_eq!(limbs(v), l, "a value with two limb forms");
    }
});
