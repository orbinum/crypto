//! `transcript`: the same inputs give the same bytes; the AIR's name, the chain and
//! every FRI setting each change them alone; the chain closes them; and a name is
//! length-prefixed, so moving bytes between the label and the name never collides.

use orbinum_air::config::{transcript, FriSettings, PARAMS};

use crate::support::CHAIN;

const AIR: &str = "orbinum/unshield/v2";

#[test]
fn the_same_inputs_give_the_same_transcript() {
    assert_eq!(
        transcript(&PARAMS, AIR, &CHAIN),
        transcript(&PARAMS, AIR, &CHAIN)
    );
}

#[test]
fn the_chain_closes_the_transcript() {
    let t = transcript(&PARAMS, AIR, &CHAIN);
    assert_eq!(&t[t.len() - 32..], &CHAIN);
}

#[test]
fn every_input_changes_the_transcript_alone() {
    let base = transcript(&PARAMS, AIR, &CHAIN);
    assert_ne!(
        transcript(&PARAMS, "orbinum/unshield-call/v2", &CHAIN),
        base,
        "AIR name"
    );
    assert_ne!(
        transcript(&PARAMS, "orbinum/unshield/v2 ", &CHAIN),
        base,
        "AIR name length"
    );
    for byte in [0, 17, 31] {
        let mut other = CHAIN;
        other[byte] ^= 1;
        assert_ne!(transcript(&PARAMS, AIR, &other), base, "chain byte {byte}");
    }
    let bump: [fn(&mut FriSettings); 8] = [
        |s| s.log_blowup += 1,
        |s| s.num_queries += 1,
        |s| s.max_log_arity += 1,
        |s| s.log_final_poly_len += 1,
        |s| s.batch_pow_bits += 1,
        |s| s.commit_pow_bits += 1,
        |s| s.query_pow_bits += 1,
        |s| s.ood_pow_bits += 1,
    ];
    for (i, f) in bump.iter().enumerate() {
        let mut s = PARAMS;
        f(&mut s);
        assert_ne!(transcript(&s, AIR, &CHAIN), base, "setting {i}");
    }
}

#[test]
fn a_name_is_length_prefixed() {
    let a = transcript(&PARAMS, "ab", &CHAIN);
    let b = transcript(&PARAMS, "a", &CHAIN);
    assert_ne!(a[..a.len() - 32 - 8 * 13], b[..b.len() - 32 - 8 * 13]);
    assert_eq!(a.len(), b.len() + 1);
}
