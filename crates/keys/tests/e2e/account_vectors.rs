//! `vectors/account.json`: the ML-DSA-44 account key of known roots' accounts, its
//! EVM address and account, and signatures over fixed messages, so the runtime, the
//! wallet and every client agree on keys, accounts and signatures
//! (`UPDATE_VECTORS=1` regenerates it). Every pinned signature verifies, the
//! deterministic ones are rebuilt byte for byte, and the hedged one verifies.

use orbinum_keys::derive::WalletRoot;
use orbinum_keys::signing::{
    PublicKey1312, BIND_KEY_CONTEXT, EXTRINSIC_CONTEXT, PUBLIC_KEY_BYTES, ROTATE_KEY_CONTEXT,
    SIGNATURE_BYTES,
};
use serde_json::{json, Value};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../vectors/account.json");
const MESSAGES: [&[u8]; 2] = [b"", b"orbinum extrinsic payload"];

fn signed(root: &WalletRoot, account: u32, context: &[u8], message: &[u8], rnd: [u8; 32]) -> Value {
    let sig = root
        .signing_key(account)
        .sign(context, message, &rnd)
        .unwrap();
    json!({
        "context": String::from_utf8(context.to_vec()).unwrap(),
        "message": hex::encode(message),
        "randomness": hex::encode(rnd),
        "signature": hex::encode(sig),
    })
}

fn built() -> Value {
    let cases: Vec<Value> = [(1u8, 0u32), (2, 0), (2, 1)]
        .iter()
        .map(|&(seed, account)| {
            let root = WalletRoot::from_bytes([seed; 32]);
            let pk = root.signing_key(account).public_key();
            let mut signatures: Vec<Value> = MESSAGES
                .iter()
                .map(|m| signed(&root, account, EXTRINSIC_CONTEXT, m, [0; 32]))
                .collect();
            signatures.push(signed(&root, account, BIND_KEY_CONTEXT, b"bind", [0; 32]));
            signatures.push(signed(
                &root,
                account,
                ROTATE_KEY_CONTEXT,
                b"rotate",
                [0; 32],
            ));
            signatures.push(signed(
                &root,
                account,
                EXTRINSIC_CONTEXT,
                b"hedged",
                [0x5a; 32],
            ));
            json!({
                "root": hex::encode([seed; 32]),
                "account": account,
                "public_key": hex::encode(pk.as_bytes()),
                "address": hex::encode(pk.address()),
                "account_id": hex::encode(pk.account_id()),
                "signatures": signatures,
            })
        })
        .collect();
    json!({ "scheme": "ML-DSA-44", "scheme_byte": 1, "cases": cases })
}

#[test]
fn vectors() {
    let built = built();
    if std::env::var("UPDATE_VECTORS").is_ok() {
        std::fs::write(FILE, serde_json::to_string_pretty(&built).unwrap() + "\n").unwrap();
        return;
    }
    let pinned: Value =
        serde_json::from_str(&std::fs::read_to_string(FILE).expect("run with UPDATE_VECTORS=1"))
            .unwrap();
    assert_eq!(
        built, pinned,
        "account keys changed: restored wallets lose their post-quantum accounts"
    );
}

#[test]
fn every_pinned_signature_verifies_under_its_key() {
    for case in built()["cases"].as_array().unwrap() {
        let pk: [u8; PUBLIC_KEY_BYTES] = hex::decode(case["public_key"].as_str().unwrap())
            .unwrap()
            .try_into()
            .unwrap();
        let pk = PublicKey1312::from_bytes(&pk);
        let id: [u8; 32] = hex::decode(case["account_id"].as_str().unwrap())
            .unwrap()
            .try_into()
            .unwrap();
        assert_eq!(hex::encode(&id[..20]), case["address"].as_str().unwrap());
        assert_eq!(id[20..], [0u8; 12]);
        assert_eq!(pk.account_id(), id);
        for s in case["signatures"].as_array().unwrap() {
            let sig: [u8; SIGNATURE_BYTES] = hex::decode(s["signature"].as_str().unwrap())
                .unwrap()
                .try_into()
                .unwrap();
            let msg = hex::decode(s["message"].as_str().unwrap()).unwrap();
            assert!(pk.verify(s["context"].as_str().unwrap().as_bytes(), &msg, &sig));
        }
    }
}
