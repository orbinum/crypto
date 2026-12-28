//! Every label is distinct, under `orbinum/v1/`, and short enough for its one-byte
//! length prefix.

use orbinum_memo::kdf::labels;

#[test]
fn every_label_is_distinct_and_versioned() {
    let all = [
        labels::CHANNEL,
        labels::CHAIN,
        labels::MESSAGE_KEY,
        labels::MESSAGE_TAG,
        labels::OUTGOING_KEY,
        labels::OUTGOING_TAG,
        labels::NOTE_KEY,
    ];
    for (i, a) in all.iter().enumerate() {
        assert!(a.starts_with(b"orbinum/v1/"));
        assert!(a.len() < 256);
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
