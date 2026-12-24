//! `config`: the configuration of one AIR on one chain. Its transcript starts from
//! `transcript` (the AIR's name, the settings, the chain's id); the prover's seeds
//! (`prover_seeds`, never raw entropy) mask it: the first 32 bytes seed the leaf
//! salts, the last 32 the FRI masks. The verifier never draws randomness, so it
//! passes zeros.

use p3_fri::HidingFriPcs;
use p3_uni_stark::StarkConfig;
use rand::rngs::StdRng;
use rand::SeedableRng;

use super::config_type::{
    ChallengeHidingMmcs, Challenger, Compress, Config, Dft, Hash, HidingMmcs,
};
use super::sizes::{CAP_HEIGHT, NUM_RANDOM_CODEWORDS};
use super::transcript::transcript;
use crate::config::params::{FriSettings, CHAIN_ID_BYTES, PROVER_ENTROPY_BYTES};
use crate::config::sha3::{Sha3_256, Sha3_384};

pub fn config(
    s: &FriSettings,
    air_id: &str,
    chain: &[u8; CHAIN_ID_BYTES],
    seeds: &[u8; PROVER_ENTROPY_BYTES],
) -> Config {
    let seed = |half: usize| -> [u8; 32] { seeds[32 * half..32 * half + 32].try_into().unwrap() };
    let mmcs = HidingMmcs::new(
        Hash::new(Sha3_384),
        Compress::new(Sha3_384),
        CAP_HEIGHT,
        StdRng::from_seed(seed(0)),
    );
    let fri = s.fri(ChallengeHidingMmcs::new(mmcs.clone()));
    let pcs = HidingFriPcs::new(
        Dft::default(),
        mmcs,
        fri,
        NUM_RANDOM_CODEWORDS,
        StdRng::from_seed(seed(1)),
    );
    let challenger = Challenger::from_hasher(transcript(s, air_id, chain), Sha3_256);
    StarkConfig::new(pcs, challenger).with_ood_proof_of_work_bits(s.ood_pow_bits)
}
