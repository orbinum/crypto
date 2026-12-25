//! Shared test vectors (S1). Every other implementation of these primitives
//! (wallet SDK, indexer, node) must reproduce `vectors/primitives.json`.
//!
//!     cargo test -p orbinum-primitives                      # check
//!     UPDATE_VECTORS=1 cargo test -p orbinum-primitives     # regenerate
//!
//! Field elements are canonical `u32`; values are decimal strings (u128 does not
//! fit a JSON number); digests are also given as 48 bytes in hex.
//!
//! The inputs come from SplitMix64 (`support::Rng`), a fixed, documented generator,
//! so other languages can rebuild them.
//!
//! `els`: field elements as canonical `u32`. `hex`: a digest's 48 bytes in hex.
//! `build`: the whole vectors document, rebuilt from the primitives.

use orbinum_primitives::merkle::{self, PathStep, TREE_DEPTH};
use orbinum_primitives::note;
use orbinum_primitives::value::limbs;
use orbinum_primitives::{
    digest_to_bytes, Digest, Hasher, DIGEST_ELEMS, F, HALF_FULL_ROUNDS, PARTIAL_ROUNDS, WIDTH,
};
use p3_field::{PrimeCharacteristicRing, PrimeField32};
use serde_json::{json, Value};

use crate::support::Rng;

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../vectors/primitives.json");

fn els(xs: &[F]) -> Value {
    json!(xs.iter().map(|x| x.as_canonical_u32()).collect::<Vec<_>>())
}

fn hex(d: &Digest) -> Value {
    json!(digest_to_bytes(d)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>())
}

fn build() -> Value {
    let h = Hasher::new();
    let mut rng = Rng(0x0b1_2026_1207);

    let mut permute = vec![];
    let fixed: [[F; WIDTH]; 2] = [
        [F::ZERO; WIDTH],
        core::array::from_fn(|i| F::from_u32(i as u32)),
    ];
    for input in fixed
        .into_iter()
        .chain((0..3).map(|_| core::array::from_fn(|_| rng.element())))
    {
        permute.push(json!({ "input": els(&input), "output": els(&h.permute(input)) }));
    }

    let mut compress = vec![];
    for _ in 0..3 {
        let (l, r) = (rng.digest(), rng.digest());
        compress
            .push(json!({ "left": els(&l), "right": els(&r), "output": els(&h.compress(&l, &r)) }));
    }

    let mut notes = vec![];
    let values = [0u128, 1, 5_000_000_000_000_000_000, u128::MAX, rng.u128()];
    let positions = [0u32, 1, 5, (1 << TREE_DEPTH) - 1, 0x5_a5a5];
    let trees = [0u32, 0, 3, 4095, 1];
    for (i, ((value, position), tree)) in values.into_iter().zip(positions).zip(trees).enumerate() {
        let sk = rng.digest();
        let blinding = rng.digest();
        let asset = if i == 3 { F::ORDER_U32 - 1 } else { i as u32 };
        let owner = note::owner(&h, &sk);
        let hidden = note::hidden_owner(&h, &owner, &blinding);
        let cm = note::commitment(&h, value, asset, &owner, &blinding).unwrap();
        assert_eq!(
            note::commitment_from_hidden(&h, value, asset, &hidden).unwrap(),
            cm
        );
        let nk = note::nullifier_key(&h, &sk);
        let nf = note::nullifier(&h, &cm, tree, position, &nk);
        notes.push(json!({
            "sk": els(&sk),
            "value": value.to_string(),
            "value_limbs": els(&limbs(value)),
            "asset": asset,
            "blinding": els(&blinding),
            "owner": els(&owner),
            "hidden_owner": els(&hidden),
            "commitment": els(&cm),
            "commitment_hex": hex(&cm),
            "nullifier_key": els(&nk),
            "tree": tree,
            "position": position,
            "nullifier": els(&nf),
            "nullifier_hex": hex(&nf),
        }));
    }

    let mut paths = vec![];
    for index in [0u32, 5, (1 << TREE_DEPTH) - 1] {
        let leaf = rng.digest();
        let path: Vec<PathStep> = (0..TREE_DEPTH)
            .map(|l| PathStep {
                sibling: rng.digest(),
                right: (index >> l) & 1 == 1,
            })
            .collect();
        let root = merkle::root(&h, &leaf, &path).unwrap();
        assert_eq!(merkle::position(&path), index);
        paths.push(json!({
            "leaf": els(&leaf),
            "index": index,
            "siblings": path.iter().map(|s| els(&s.sibling)).collect::<Vec<_>>(),
            "root": els(&root),
            "root_hex": hex(&root),
        }));
    }

    json!({
        "version": 4,
        "field": { "name": "KoalaBear", "modulus": F::ORDER_U32 },
        "hash": format!(
            "Poseidon1 width {WIDTH}, x^3, {} full + {PARTIAL_ROUNDS} partial rounds, Orbinum's Grain constants; compress(l, r) = permute(l ‖ r)[0..{DIGEST_ELEMS}]",
            2 * HALF_FULL_ROUNDS
        ),
        "encoding": format!(
            "field elements as canonical u32; digests as {DIGEST_ELEMS} elements or {} bytes (u32 little-endian); u128 as decimal strings",
            4 * DIGEST_ELEMS
        ),
        "tags": { "owner": 1, "note": 2, "nullifier": 3, "nullifier_key": 6 },
        "permute": permute,
        "compress": compress,
        "notes": notes,
        "merkle": { "depth": TREE_DEPTH, "path_bit": "bit l of index = 1 means the node is the right child at level l", "cases": paths },
    })
}

#[test]
fn vectors_match_the_pinned_file() {
    let built = build();
    if std::env::var("UPDATE_VECTORS").is_ok() {
        std::fs::write(FILE, serde_json::to_string_pretty(&built).unwrap() + "\n").unwrap();
        return;
    }
    let pinned: Value = serde_json::from_str(
        &std::fs::read_to_string(FILE).expect("vectors file; run with UPDATE_VECTORS=1"),
    )
    .unwrap();
    assert_eq!(
        built, pinned,
        "primitives changed: every consumer of the vectors breaks"
    );
}
