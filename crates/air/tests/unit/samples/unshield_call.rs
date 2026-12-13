//! `samples::unshield_call`: the `unshield` spend with call index `index`: a call
//! statement whose digest is the spending key's call account `index`.

use orbinum_air::samples::{unshield, unshield_call};
use orbinum_air::unshield::Kind;
use orbinum_primitives::{call, Hasher};

#[test]
fn it_is_the_same_spend_into_a_call_account() {
    let h = Hasher::new();
    let w = unshield_call(600, 10, 3);
    assert_eq!(w.call_index, Some(3));
    assert_eq!(w.sk, unshield(600, 10).sk);
    let s = w.statement().unwrap();
    assert_eq!(s.kind(), Kind::Call);
    let view = call::view_key(&h, &w.sk);
    assert_eq!(s.call, Some(call::call_digest(&h, &view, 3).unwrap()));
}
