//! `Config`: the STARK configuration type: `HidingFriPcs` over SHA3-384 Merkle
//! trees with salted leaves, challenges in `Challenge`, and a SHA3-256 transcript.
//!
//! The parts `config` builds it from, for this folder only: `Hash` (leaves),
//! `Compress` (nodes), `Dft`, `Challenger` (the transcript), `HidingMmcs` (the
//! salted trace commitment) and `ChallengeHidingMmcs` (the same over the
//! extension). The file is `config_type` because `config.rs` holds the function
//! `config`.

use p3_challenger::{HashChallenger, SerializingChallenger32};
use p3_commit::ExtensionMmcs;
use p3_dft::Radix2DitParallel;
use p3_fri::HidingFriPcs;
use p3_merkle_tree::MerkleTreeHidingMmcs;
use p3_symmetric::{CompressionFunctionFromHasher, SerializingHasher};
use p3_uni_stark::StarkConfig;
use rand::rngs::StdRng;

use orbinum_primitives::F;

use super::challenge::Challenge;
use super::sizes::{DIGEST_WORDS, SALT_ELEMS};
use crate::config::sha3::{Sha3_256, Sha3_384};

pub(super) type Hash = SerializingHasher<Sha3_384>;
pub(super) type Compress = CompressionFunctionFromHasher<Sha3_384, 2, DIGEST_WORDS>;
pub(super) type Dft = Radix2DitParallel<F>;
pub(super) type Challenger = SerializingChallenger32<F, HashChallenger<u8, Sha3_256, 32>>;
pub(super) type HidingMmcs =
    MerkleTreeHidingMmcs<F, u64, Hash, Compress, StdRng, 2, DIGEST_WORDS, SALT_ELEMS>;
pub(super) type ChallengeHidingMmcs = ExtensionMmcs<F, Challenge, HidingMmcs>;
pub type Config = StarkConfig<
    HidingFriPcs<F, Dft, HidingMmcs, ChallengeHidingMmcs, StdRng>,
    Challenge,
    Challenger,
>;
