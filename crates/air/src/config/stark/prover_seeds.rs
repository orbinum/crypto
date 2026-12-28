//! `prover_seeds`: the seeds `prover_config` masks a proof with, hedged. SHAKE256 over a
//! domain label, the AIR's name, the chain's id, the public values, the whole trace (the
//! witness, the spending key with it) and the caller's entropy, each length-prefixed. The
//! same inputs make the same proof; a statement or a witness that differs in any element
//! gets other masks, so even a repeated or broken entropy source never masks two different
//! transcripts alike, and a retried proof repeats itself byte for byte. Entropy of zeros
//! alone is refused (`None`): it only comes from a source that is broken or was never
//! filled. The SHAKE256 state, the buffer the trace passes through and the seeds are
//! wiped; the trace itself belongs to the caller.
//!
//! The byte-for-byte retry, and the guarantee that equal seeds never mask two transcripts,
//! hold for the sequential prover, the one wallets ship. With `parallel`, Plonky3's threads
//! draw from the seeded generator in no fixed order, so equal seeds can place equal
//! randomness differently: a parallel prover must take fresh entropy for every proof.

use p3_field::PrimeField32;
use p3_matrix::dense::RowMajorMatrix;
use p3_matrix::Matrix;
use shake::{ExtendableOutput, Shake256, Update, XofReader};
use zeroize::Zeroizing;

use orbinum_primitives::F;

use super::seeds::ProverSeeds;
use crate::config::params::{CHAIN_ID_BYTES, PROVER_ENTROPY_BYTES};

const DOMAIN: &[u8] = b"orbinum/prover-seeds/v1";
const CHUNK: usize = 4096;

pub fn prover_seeds(
    air_id: &str,
    chain: &[u8; CHAIN_ID_BYTES],
    public_values: &[F],
    trace: &RowMajorMatrix<F>,
    entropy: &[u8; PROVER_ENTROPY_BYTES],
) -> Option<ProverSeeds> {
    if entropy.iter().all(|&b| b == 0) {
        return None;
    }
    let mut shake = Shake256::default();
    for part in [DOMAIN, air_id.as_bytes(), chain] {
        shake.update(&(part.len() as u64).to_le_bytes());
        shake.update(part);
    }
    shake.update(&(public_values.len() as u64).to_le_bytes());
    absorb(&mut shake, public_values);
    shake.update(&(trace.width() as u64).to_le_bytes());
    shake.update(&(trace.height() as u64).to_le_bytes());
    absorb(&mut shake, &trace.values);
    shake.update(entropy);
    let mut seeds = ProverSeeds([0u8; PROVER_ENTROPY_BYTES]);
    shake.finalize_xof().read(&mut seeds.0);
    Some(seeds)
}

fn absorb(shake: &mut Shake256, values: &[F]) {
    let mut buf = Zeroizing::new([0u8; CHUNK]);
    for chunk in values.chunks(CHUNK / 4) {
        for (i, v) in chunk.iter().enumerate() {
            buf[4 * i..4 * i + 4].copy_from_slice(&v.as_canonical_u32().to_le_bytes());
        }
        shake.update(&buf[..4 * chunk.len()]);
    }
}
