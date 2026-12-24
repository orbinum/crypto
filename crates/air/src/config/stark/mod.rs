//! The Plonky3 types of a proof, and `config`, the configuration built from the
//! prover's seeds (`prover_seeds`) and the transcript's seed (`transcript`).
//!
//! ```text
//! sizes         the extension degree, the digest and salt widths, the soundness inputs
//! challenge     Challenge: the extension field FRI draws its challenges from
//! config_type   Config: the STARK configuration type, and the parts it is built from
//! proof         Proof: a proof under `Config`
//! config        config: the configuration built from the prover's seeds
//! prover_seeds  prover_seeds: the seeds, hedged on the statement and the witness
//! transcript    transcript: the transcript's seed: the AIR, the settings and the chain
//! ```
//!
//! Merkle commitments are SHA3-384 and the Fiat–Shamir transcript SHA3-256
//! (`sha3`): the proof's soundness rests on a standard hash, not on an algebraic one
//! (D14). The protocol's own hash inside the AIR is width-24 Poseidon1.

mod challenge;
mod config;
mod config_type;
mod proof;
mod prover_seeds;
mod sizes;
mod transcript;

pub use challenge::Challenge;
pub use config::config;
pub use config_type::Config;
pub use proof::Proof;
pub use prover_seeds::prover_seeds;
pub use sizes::{
    CAP_HEIGHT, COLLISION_BITS, DIGEST_WORDS, EXT_DEGREE, MODULUS_BITS, NUM_RANDOM_CODEWORDS,
    SALT_ELEMS,
};
pub use transcript::transcript;
