//! `FriSettings`: `PARAMS` are the pinned production settings, and `fri` hands each
//! setting to Plonky3: fewer queries or a smaller blowup lose proven bits, and
//! commit grinding adds them back (seen through `security`, the crate's use of
//! `fri`).

use orbinum_air::config::{security, FriSettings, PARAMS};
use orbinum_air::unshield::{UnshieldAir, TRACE_ROWS};

fn proven(s: &FriSettings) -> usize {
    security(&UnshieldAir::new(), s, TRACE_ROWS.trailing_zeros() as usize).proven
}

#[test]
fn params_are_the_pinned_production_settings() {
    assert_eq!(
        PARAMS,
        FriSettings {
            log_blowup: 5,
            num_queries: 52,
            max_log_arity: 2,
            log_final_poly_len: 4,
            batch_pow_bits: 12,
            commit_pow_bits: 4,
            query_pow_bits: 12,
            ood_pow_bits: 12,
        }
    );
}

#[test]
fn fewer_queries_or_a_smaller_blowup_lose_proven_bits() {
    let full = proven(&PARAMS);
    let fewer = proven(&FriSettings {
        num_queries: PARAMS.num_queries / 2,
        ..PARAMS
    });
    let narrower = proven(&FriSettings {
        log_blowup: 1,
        ..PARAMS
    });
    assert!(fewer < full, "{fewer} vs {full}");
    assert!(narrower < full, "{narrower} vs {full}");
}

#[test]
fn query_grinding_adds_proven_bits() {
    let none = proven(&FriSettings {
        query_pow_bits: 0,
        ..PARAMS
    });
    assert!(none < proven(&PARAMS));
}
