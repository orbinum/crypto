//! `err` reads as `context: Debug`: the field that failed, then the underlying error's
//! debug form, for a hex error, a field error and a decimal error alike.

use orbinum_wasm::api::{self, Error};

#[test]
fn the_message_is_the_context_then_the_debug_form() {
    assert_eq!(api::owner("abc"), Err(Error("sk: OddLength".into())));
    let view = api::view_key(&[1u8; 32], 0).unwrap();
    assert_eq!(
        api::call_digest(&view, u32::MAX),
        Err(Error("call index: CallIndexOutOfRange".into()))
    );
    let sk = api::spending_key(&[1u8; 32], 0).unwrap();
    assert_eq!(
        api::note_commitment("1.5", 0, &sk, &sk),
        Err(Error("value: ParseIntError { kind: InvalidDigit }".into()))
    );
}

#[test]
fn errors_compare_by_their_message() {
    assert_eq!(Error("a".into()), Error("a".into()));
    assert_ne!(Error("a".into()), Error("b".into()));
    assert_eq!(format!("{:?}", Error("a".into())), "Error(\"a\")");
}
