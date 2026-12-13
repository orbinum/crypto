//! `samples::unshield`: `amount` and `fee` out of a 1000-unit note of asset 0, the
//! rest as change, to the fixed recipient and memo hash; an honest witness with a
//! statement and no call.

use orbinum_air::samples::unshield;
use orbinum_air::unshield::Kind;

#[test]
fn it_is_an_honest_unshield_with_change() {
    let w = unshield(600, 10);
    assert_eq!((w.note_value, w.asset, w.change_value), (1000, 0, 390));
    assert_eq!((w.recipient, w.memo_hash), ([0xab; 32], [0xcd; 32]));
    assert!(w.raw().is_ok());
    let s = w.statement().unwrap();
    assert_eq!(s.kind(), Kind::Plain);
    assert!(s.change_commitment.is_some());
    assert_eq!(
        unshield(990, 10).statement().unwrap().change_commitment,
        None
    );
}
