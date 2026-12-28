//! The Plonky3 types of a proof, and the configurations a proof is made and verified with,
//! built from the prover's seeds (`prover_seeds`) and the transcript's seed (`transcript`).
//!
//! ```text
//! sizes            the extension degree, the digest and salt widths, the soundness inputs
//! challenge        Challenge: the extension field FRI draws its challenges from
//! config_type      Config: the STARK configuration type, and the parts it is built from
//! proof            Proof: a proof under `Config`
//! config           the configuration of one AIR on one chain, masked by some seeds
//! prover_config    prover_config: the configuration a proof is made with
//! verifier_config  verifier_config: the configuration a proof is verified with
//! seeds            ProverSeeds: the seeds a proof is masked with, wiped when dropped
//! prover_seeds     prover_seeds: the seeds, hedged on the statement and the witness
//! transcript       transcript: the transcript's seed: the AIR, the settings and the chain
//! ```
//!
//! Merkle commitments are SHA3-384 and the Fiat–Shamir transcript SHA3-256
//! (`sha3`): the proof's soundness rests on a standard hash, not on an algebraic one
//! (D14). The protocol's own hash inside the AIR is width-24 Poseidon1.

mod challenge;
mod config;
mod config_type;
mod proof;
mod prover_config;
mod prover_seeds;
mod seeds;
mod sizes;
mod transcript;
mod verifier_config;

pub use challenge::Challenge;
pub use config_type::Config;
pub use proof::Proof;
pub use prover_config::prover_config;
pub use prover_seeds::prover_seeds;
pub use seeds::ProverSeeds;
pub use sizes::{
    CAP_HEIGHT, COLLISION_BITS, DIGEST_WORDS, EXT_DEGREE, MODULUS_BITS, NUM_RANDOM_CODEWORDS,
    SALT_ELEMS,
};
pub use transcript::transcript;
pub use verifier_config::verifier_config;
