//! Writes the starting corpus of each byte-level target under `corpus/<target>/`: the honest
//! proofs for the proof targets, the pinned memos and a note plaintext for `memos`, the
//! pinned addresses and bundles for `addresses`. The fuzzer mutates these from the first run.

use std::fs;
use std::path::Path;

use orbinum_fuzz::fixtures::{address_case, memo_case, transfer_case, unshield_case};
use orbinum_memo::NotePlaintext;

fn write(target: &str, name: &str, bytes: &[u8]) {
    let dir = Path::new("corpus").join(target);
    fs::create_dir_all(&dir).expect("corpus directory");
    fs::write(dir.join(name), bytes).expect("seed written");
}

fn main() {
    let u = unshield_case();
    let t = transfer_case();
    for (target, name, proof) in [
        ("proof_unshield", "plain", &u.plain.1),
        ("proof_unshield", "call", &u.call.1),
        ("proof_transfer", "n2", &t.shapes[0].1),
        ("proof_transfer", "n4", &t.shapes[1].1),
        ("proof_transfer", "n8", &t.shapes[2].1),
        ("proof_wire", "unshield", &u.plain.1),
        ("proof_wire", "call", &u.call.1),
        ("proof_wire", "transfer", &t.proof),
    ] {
        write(target, name, proof);
    }
    let m = memo_case();
    write("memos", "tagged", &m.tagged);
    write("memos", "handshake", &m.handshake);
    let note = NotePlaintext {
        value: 1000,
        asset: 0,
        blinding: [0x11; 48],
    };
    write("memos", "plaintext", &note.encode());
    let a = address_case();
    for (i, text) in a.addresses.iter().enumerate() {
        write("addresses", &format!("address-{i}"), text.as_bytes());
    }
    for (i, bundle) in a.bundles.iter().enumerate() {
        write("addresses", &format!("bundle-{i}"), bundle);
    }
}
