//! `security`: the proven (round-by-round, Johnson regime) and conjectured soundness
//! of `air` under `s` from `p3-security`. Under ZK the committed trace is one bit
//! taller than the witness, so both are computed at `log_trace_rows + 1`. The file is
//! `soundness` because a `security` inside `security` is clippy's
//! `module_inception`.

use p3_field::coset::TwoAdicMultiplicativeCoset;
use p3_field::PrimeCharacteristicRing;
use p3_security::GrindingSites;
use p3_uni_stark::{
    AirLayout, ConjecturedSecurity, OpeningShape, ProvenSecurity, StarkSecurityParams,
};

use orbinum_primitives::F;

use super::security_bits::SecurityBits;
use crate::config::params::FriSettings;
use crate::config::stark::{Challenge, COLLISION_BITS, MODULUS_BITS, NUM_RANDOM_CODEWORDS};

pub fn security<A>(air: &A, s: &FriSettings, log_trace_rows: usize) -> SecurityBits
where
    A: p3_air::Air<p3_air::SymbolicAirBuilder<F, Challenge>>,
{
    let fri = s.fri(());
    let params = StarkSecurityParams::from_air::<F, Challenge, _>(
        fri.security_regime(),
        air,
        AirLayout::from_air::<F>(air),
        TwoAdicMultiplicativeCoset::new(F::ONE, log_trace_rows).unwrap(),
        MODULUS_BITS,
        COLLISION_BITS,
        2,
        OpeningShape::hiding(NUM_RANDOM_CODEWORDS),
        GrindingSites {
            out_of_domain: s.ood_pow_bits,
            ..fri.grinding_sites()
        },
    );
    let proven = ProvenSecurity::compute_from_proof(log_trace_rows + 1, &params);
    let conjectured = ConjecturedSecurity::compute_from_params(&params, log_trace_rows + 1);
    SecurityBits {
        proven: proven.unique_decoding_bits.max(proven.list_decoding_bits),
        conjectured: conjectured.security_bits,
    }
}
