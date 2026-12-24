//! `seal_handshake` is the memo crate's handshake to the bundle's key and owner, with
//! the account's encapsulation seed and outgoing secret of the index, so the same call
//! seals the same memo, under the commitment of the note to the bundle's owner. It
//! refuses a bundle it cannot read, an address it cannot decode, and a bundle that is
//! not the address's.

use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_memo::{account, handshake, NotePlaintext};
use orbinum_primitives::digest_to_bytes;
use orbinum_wasm::api::{self, Error};
use serde_json::Value;

use crate::support::{cm, note, parse, ALICE, BOB};

fn seal(address: &str, bundle: &str) -> Result<Value, Error> {
    api::seal_handshake(&ALICE, 0, 2, address, bundle, &note("8")).map(|s| parse(&s))
}

#[test]
fn it_is_the_memo_crates_handshake() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let bundle_hex = bob["bundle"].as_str().unwrap();
    let sealed = seal(bob["address"].as_str().unwrap(), bundle_hex).unwrap();
    let alice = WalletRoot::from_bytes(ALICE);
    let bundle = Bundle::from_bytes(&hex::decode(bundle_hex).unwrap()).unwrap();
    let plain = NotePlaintext {
        value: 8,
        asset: 0,
        blinding: [0x11; 48],
    };
    let leaf: [u8; 48] = hex::decode(cm(bob["owner"].as_str().unwrap(), "8"))
        .unwrap()
        .try_into()
        .unwrap();
    let (memo, ck) = handshake::seal(
        &bundle.kem,
        &digest_to_bytes(&bundle.owner),
        &alice.encapsulation_seed(0, 2, &bundle.kem),
        &account::outgoing_secret(&alice, 0, 2),
        &leaf,
        &plain,
    );
    assert_eq!(sealed["memo"], hex::encode(memo));
    assert_eq!(sealed["channel"], hex::encode(ck.0));
    assert_eq!(
        seal(bob["address"].as_str().unwrap(), &format!("0x{bundle_hex}")).unwrap(),
        sealed
    );
}

#[test]
fn a_bundle_or_address_it_cannot_read_is_refused() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let address = bob["address"].as_str().unwrap();
    assert_eq!(
        seal(address, "zz"),
        Err(Error(
            "bundle: InvalidHexCharacter { c: 'z', index: 0 }".into()
        ))
    );
    assert_eq!(
        seal(address, "00"),
        Err(Error("bundle: WrongLength".into()))
    );
    assert_eq!(
        seal("orbpq1nope", bob["bundle"].as_str().unwrap()),
        Err(Error("address: Encoding".into()))
    );
}

#[test]
fn a_bundle_that_is_not_the_addresss_is_refused() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let bob1 = parse(&api::account_address(&BOB, 1).unwrap());
    assert_eq!(
        seal(
            bob["address"].as_str().unwrap(),
            bob1["bundle"].as_str().unwrap()
        ),
        Err(Error("bundle: does not hash to the address".into()))
    );
}
