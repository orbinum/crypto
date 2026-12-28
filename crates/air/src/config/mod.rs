//! The STARK configuration: at least 132 proven bits under the DKT26 bound (D3b, D11).
//!
//! ```text
//! params     the FRI settings every proof is made with, and the trace height they need
//! sha3       SHA3-384 and SHA3-256, the commitment and transcript hashes
//! stark      the Plonky3 types, the prover's hedged seeds, the transcript's seed and the
//!            configuration built from them
//! security   proven and conjectured soundness of an AIR under some settings
//! ```
//!
//! - FRI challenges in the degree-5 extension of KoalaBear (the trinomial
//!   `X^5 + X^2 − 1`, the only degree-5 form Plonky3 offers for it).
//! - Merkle commitments over SHA3-384 (192 bits of generic collision
//!   resistance, ~128 against a quantum collision search) and Fiat–Shamir over
//!   SHA3-256, FIPS 202 both. The transcript starts from the AIR's name, the
//!   settings and the chain's id (`transcript`). Chosen by benchmark over Poseidon2, Keccak-256,
//!   SHA-256 and BLAKE3: 4–5× faster to prove than width-32 Poseidon2, smaller
//!   proofs, and the conjectured bits kept.
//! - Zero knowledge: `HidingFriPcs` with salted leaves (5 elements, 155 bits).
//!
//! The proven bits are classical. Against a quantum adversary, Fiat–Shamir soundness in the
//! quantum random-oracle model falls as about T²·ε for T hash queries: at ε = 2^-132, a
//! forgery needs about 2^66 quantum queries.
//!
//! The protocol's own hash (notes, nullifiers, the pool tree, inside the AIR) is
//! a different thing: width-24 Poseidon1 with 12-element digests.

pub mod params;
pub mod security;
pub mod sha3;
pub mod stark;

pub use params::{
    rows_for_zk, zk_budget_holds, FriSettings, CHAIN_ID_BYTES, MIN_PROVEN_BITS, PARAMS,
    PROVER_ENTROPY_BYTES,
};
pub use security::{security, SecurityBits};
pub use stark::{
    prover_config, prover_seeds, transcript, verifier_config, Challenge, Config, Proof,
    ProverSeeds, COLLISION_BITS, DIGEST_WORDS, EXT_DEGREE, MODULUS_BITS, NUM_RANDOM_CODEWORDS,
    SALT_ELEMS,
};
