//! `kdf` is `SHAKE256(len(label) ‖ label ‖ parts…)`, rebuilt here from SHAKE256
//! directly: deterministic, separated by its label, the length prefix keeping a label
//! from running into the parts, and a shorter output the prefix of a longer one.

use orbinum_memo::kdf::{kdf, labels};
use shake::{ExtendableOutput, Shake256, Update, XofReader};

fn shake<const N: usize>(input: &[u8]) -> [u8; N] {
    let mut xof = Shake256::default();
    xof.update(input);
    let mut out = [0u8; N];
    xof.finalize_xof().read(&mut out);
    out
}

#[test]
fn it_is_shake256_of_the_length_prefixed_label_and_the_parts() {
    let mut input = vec![labels::CHAIN.len() as u8];
    input.extend_from_slice(labels::CHAIN);
    input.extend_from_slice(&[7u8; 32]);
    input.extend_from_slice(b"part");
    let expected: [u8; 32] = shake(&input);
    assert_eq!(kdf::<32>(labels::CHAIN, &[&[7u8; 32], b"part"]), expected);
    assert_eq!(kdf::<32>(labels::CHAIN, &[&[7u8; 32], b"part"]), expected);
}

#[test]
fn the_label_separates_the_domains() {
    let input = [9u8; 32];
    let outputs = [
        kdf::<32>(labels::CHANNEL, &[&input]),
        kdf::<32>(labels::CHAIN, &[&input]),
        kdf::<32>(labels::MESSAGE_KEY, &[&input]),
        kdf::<32>(labels::MESSAGE_TAG, &[&input]),
        kdf::<32>(labels::OUTGOING_KEY, &[&input]),
        kdf::<32>(labels::OUTGOING_TAG, &[&input]),
    ];
    for (i, a) in outputs.iter().enumerate() {
        for b in &outputs[i + 1..] {
            assert_ne!(a, b);
        }
    }
    assert_ne!(
        kdf::<32>(labels::CHAIN, &[&input]),
        kdf::<32>(labels::CHAIN, &[&[8u8; 32]])
    );
}

#[test]
fn the_length_prefix_keeps_the_label_from_running_into_the_parts() {
    assert_ne!(kdf::<32>(b"ab", &[b"c"]), kdf::<32>(b"a", &[b"bc"]));
    assert_eq!(kdf::<32>(b"ab", &[b"c", b"d"]), kdf::<32>(b"ab", &[b"cd"]));
    assert_eq!(kdf::<32>(b"", &[]), shake::<32>(&[0]));
}

#[test]
fn a_shorter_output_is_the_prefix_of_a_longer_one() {
    let long = kdf::<64>(labels::MESSAGE_TAG, &[&[1u8; 32]]);
    let short = kdf::<16>(labels::MESSAGE_TAG, &[&[1u8; 32]]);
    assert_eq!(short, long[..16]);
}
