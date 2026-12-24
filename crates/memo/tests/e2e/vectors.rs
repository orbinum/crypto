//! `vectors/memo.json` pins every output for the TypeScript side: the self channel and
//! its tags, a tagged memo, a handshake, its channel and outgoing tag, each note sealed
//! under its real commitment, pinned too (`UPDATE_VECTORS=1` regenerates it).
//!
//! `cm`: the commitment of `note_of(1000)` to an owner's 48 bytes.

use orbinum_memo::{account, handshake, tagged};
use orbinum_primitives::{digest_from_bytes, digest_to_bytes, note, Hasher, DIGEST_BYTES};
use serde_json::{json, Value};

use crate::support::{bundle, note_of, owner_bytes, root};

fn cm(owner: &[u8; DIGEST_BYTES]) -> [u8; DIGEST_BYTES] {
    let n = note_of(1000);
    let c = note::commitment(
        &Hasher::new(),
        n.value,
        n.asset,
        &digest_from_bytes(owner).unwrap(),
        &digest_from_bytes(&n.blinding).unwrap(),
    )
    .unwrap();
    digest_to_bytes(&c)
}

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../vectors/memo.json");

#[test]
fn vectors() {
    let h = |b: &[u8]| hex::encode(b);
    let (alice, bob) = (root(1), root(2));
    let self_channel = account::self_channel(&alice, 0);
    let b = bundle(&bob, 0);
    let out = account::outgoing_secret(&alice, 0, 0);
    let (self_cm, bob_cm) = (cm(&owner_bytes(&alice, 0)), cm(&owner_bytes(&bob, 0)));
    let (hs, channel) = handshake::seal(
        &b.kem,
        &owner_bytes(&bob, 0),
        &alice.encapsulation_seed(0, 0, &b.kem),
        &out,
        &bob_cm,
        &note_of(1000),
    );
    let built = json!({
        "roots": { "alice": h(&[1u8; 32]), "bob": h(&[2u8; 32]) },
        "account": 0,
        "note": { "value": "1000", "asset": 0, "blinding": h(&[0x11; DIGEST_BYTES]) },
        "self_channel": h(&self_channel.0),
        "self_tags": (0..3).map(|n| h(&self_channel.message(n).tag)).collect::<Vec<_>>(),
        "alice_owner": h(&owner_bytes(&alice, 0)),
        "self_cm": h(&self_cm),
        "self_memo_n2": h(&tagged::seal(&self_channel.message(2), &self_cm, &note_of(1000))),
        "outgoing_tag_0": h(&handshake::outgoing_tag(&out)),
        "handshake": h(&hs),
        "handshake_channel": h(&channel.0),
        "channel_tag_1": h(&channel.message(1).tag),
        "bob_owner": h(&owner_bytes(&bob, 0)),
        "handshake_cm": h(&bob_cm),
    });
    if std::env::var("UPDATE_VECTORS").is_ok() {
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
