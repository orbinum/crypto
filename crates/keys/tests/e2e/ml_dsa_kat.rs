//! ML-DSA-44 against vectors from outside this repository (`../support/ml_dsa`, where
//! `SOURCES.md` names each file's origin):
//!
//! - NIST ACVP `ML-DSA-keyGen-FIPS204`: each seed gives its public key (`SecretKey`).
//! - NIST ACVP `ML-DSA-sigGen-FIPS204`, external interface, pure: each expanded key signs
//!   each message under its context to the pinned signature, deterministic and hedged.
//!   ACVP gives no seed, so the key is loaded through `ml-dsa`'s `from_expanded` and signs
//!   with the framing `SecretKey::sign` uses (`0 ‖ len(ctx) ‖ ctx ‖ M`).
//! - NIST ACVP `ML-DSA-sigVer-FIPS204`, external interface, pure: `PublicKey1312::verify`
//!   accepts exactly the signatures ACVP passes.
//! - Wycheproof `mldsa_44_sign_seed_test`: each seed gives its public key and signs each
//!   message to the pinned signature; a seed that is not 32 bytes has no key, and a context
//!   over 255 bytes no signature.
//! - Wycheproof `mldsa_44_verify_test`: `verify` accepts exactly the valid signatures; a
//!   key or a signature of the wrong length cannot be given to it.
//!
//! Only the interfaces Orbinum uses are tested: no pre-hash, no external μ. Each test
//! counts the cases it ran against the files' (25, 30, 15, 78 and 180), so a file that
//! loses cases fails.

use ml_dsa::{ExpandedSigningKey, MlDsa44, B32};
use orbinum_keys::signing::{
    PublicKey1312, SecretKey, PUBLIC_KEY_BYTES, SEED_BYTES, SIGNATURE_BYTES,
};
use serde_json::Value;

fn load(name: &str) -> Value {
    let path = format!("{}/tests/support/ml_dsa/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn bytes(v: &Value, key: &str) -> Vec<u8> {
    hex::decode(v[key].as_str().unwrap()).unwrap()
}

fn verifies(pk: &[u8], ctx: &[u8], msg: &[u8], sig: &[u8]) -> bool {
    let (Ok(pk), Ok(sig)) = (
        <[u8; PUBLIC_KEY_BYTES]>::try_from(pk),
        <[u8; SIGNATURE_BYTES]>::try_from(sig),
    ) else {
        return false;
    };
    PublicKey1312::from_bytes(&pk).verify(ctx, msg, &sig)
}

#[test]
fn acvp_key_generation() {
    let cases = load("acvp_keygen.json");
    assert_eq!(cases.as_array().unwrap().len(), 25);
    for c in cases.as_array().unwrap() {
        let seed: [u8; SEED_BYTES] = bytes(c, "seed").try_into().unwrap();
        let pk = SecretKey::from_seed(seed).public_key();
        assert_eq!(pk.as_bytes().to_vec(), bytes(c, "pk"), "tcId {}", c["tcId"]);
    }
}

#[test]
#[allow(deprecated)]
fn acvp_signature_generation() {
    let cases = load("acvp_siggen.json");
    assert_eq!(cases.as_array().unwrap().len(), 30);
    for c in cases.as_array().unwrap() {
        let sk = ExpandedSigningKey::<MlDsa44>::from_expanded(
            &bytes(c, "sk").as_slice().try_into().unwrap(),
        );
        let ctx = bytes(c, "context");
        let rnd: [u8; 32] = bytes(c, "rnd").try_into().unwrap();
        let sig = sk.sign_internal(
            &[&[0, ctx.len() as u8], &ctx, &bytes(c, "message")],
            &B32::from(rnd),
        );
        assert_eq!(
            sig.encode().to_vec(),
            bytes(c, "signature"),
            "tcId {}",
            c["tcId"]
        );
    }
}

#[test]
fn acvp_signature_verification() {
    let cases = load("acvp_sigver.json");
    assert_eq!(cases.as_array().unwrap().len(), 15);
    for c in cases.as_array().unwrap() {
        let ok = verifies(
            &bytes(c, "pk"),
            &bytes(c, "context"),
            &bytes(c, "message"),
            &bytes(c, "signature"),
        );
        assert_eq!(
            ok,
            c["valid"].as_bool().unwrap(),
            "tcId {}: {}",
            c["tcId"],
            c["reason"]
        );
    }
}

#[test]
fn wycheproof_signing_from_a_seed() {
    let groups = load("wycheproof_sign_seed.json");
    let mut ran = 0;
    for g in groups.as_array().unwrap() {
        let Ok(seed) = <[u8; SEED_BYTES]>::try_from(bytes(g, "seed")) else {
            let tests = g["tests"].as_array().unwrap();
            assert!(tests.iter().all(|t| !t["valid"].as_bool().unwrap()));
            ran += tests.len();
            continue;
        };
        let sk = SecretKey::from_seed(seed);
        assert_eq!(sk.public_key().as_bytes().to_vec(), bytes(g, "pk"));
        for t in g["tests"].as_array().unwrap() {
            ran += 1;
            let rnd: [u8; 32] = bytes(t, "rnd").try_into().unwrap();
            let sig = sk.sign(&bytes(t, "ctx"), &bytes(t, "msg"), &rnd);
            let id = format!("tcId {}: {}", t["tcId"], t["comment"]);
            if t["valid"].as_bool().unwrap() {
                assert_eq!(sig.map(|s| s.to_vec()), Some(bytes(t, "sig")), "{id}");
            } else {
                assert!(sig.is_none(), "{id}");
            }
        }
    }
    assert_eq!(ran, 78);
}

#[test]
fn wycheproof_verification() {
    let groups = load("wycheproof_verify.json");
    let mut ran = 0;
    for g in groups.as_array().unwrap() {
        let pk = bytes(g, "pk");
        for t in g["tests"].as_array().unwrap() {
            ran += 1;
            let ok = verifies(&pk, &bytes(t, "ctx"), &bytes(t, "msg"), &bytes(t, "sig"));
            assert_eq!(
                ok,
                t["valid"].as_bool().unwrap(),
                "tcId {}: {}",
                t["tcId"],
                t["comment"]
            );
        }
    }
    assert_eq!(ran, 180);
}
