//! `vectors/memo.json` pins every output for the TypeScript side: the self channel and
//! its tags, a tagged memo, a handshake, its channel and outgoing tag, each note sealed
//! under its real commitment, pinned too. `UPDATE_VECTORS=1` regenerates it, and panics
//! when `CI` is set, so a CI run never rewrites what it is meant to check.

use orbinum_memo::{account, handshake, tagged};
use orbinum_primitives::DIGEST_BYTES;
use serde_json::{json, Value};

use crate::support::{bundle, cm, hasher, note_of, owner_bytes, root};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../vectors/memo.json");

#[test]
fn vectors() {
    let h = |b: &[u8]| hex::encode(b);
    let (alice, bob) = (root(1), root(2));
    let self_channel = account::self_channel(&alice, 0);
    let (a, b) = (bundle(&alice, 0), bundle(&bob, 0));
    let out = account::outgoing_secret(&alice, 0, 0);
    let (self_cm, bob_cm) = (cm(&a.owner, &note_of(1000)), cm(&b.owner, &note_of(1000)));
    let (hs, channel) = handshake::seal(hasher(), &alice, 0, 0, &b, &note_of(1000)).unwrap();
    let self_memo =
        tagged::seal(hasher(), &self_channel.message(2), &a.owner, &note_of(1000)).unwrap();
    let built = json!({
        "roots": { "alice": h(&[1u8; 32]), "bob": h(&[2u8; 32]) },
        "account": 0,
        "note": { "value": "1000", "asset": 0, "blinding": h(&[0x11; DIGEST_BYTES]) },
        "self_channel": h(&self_channel.0),
        "self_tags": (0..3).map(|n| h(&self_channel.message(n).tag)).collect::<Vec<_>>(),
        "alice_owner": h(&owner_bytes(&alice, 0)),
        "self_cm": h(&self_cm),
        "self_memo_n2": h(&self_memo),
        "outgoing_tag_0": h(&handshake::outgoing_tag(&out)),
        "handshake": h(&hs),
        "handshake_channel": h(&channel.0),
        "channel_tag_1": h(&channel.message(1).tag),
        "bob_owner": h(&owner_bytes(&bob, 0)),
        "handshake_cm": h(&bob_cm),
    });
    if std::env::var("UPDATE_VECTORS").is_ok() {
        assert!(
            std::env::var("CI").is_err(),
            "UPDATE_VECTORS is set under CI: the vectors are checked there, never rewritten"
        );
        std::fs::write(FILE, serde_json::to_string_pretty(&built).unwrap() + "\n").unwrap();
        return;
    }
    let pinned: Value =
        serde_json::from_str(&std::fs::read_to_string(FILE).expect("run with UPDATE_VECTORS=1"))
            .unwrap();
    assert_eq!(
        built, pinned,
        "memos changed: every wallet that scans the chain breaks"
    );
}
