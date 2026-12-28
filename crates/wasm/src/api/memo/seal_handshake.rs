//! `seal_handshake`: a note (`NoteJson`) sealed in the account's `index`-th handshake,
//! as `Sealed`. It takes the recipient's `orbpq1` address and bundle and refuses a
//! bundle that does not hash to the address, or whose key fails FIPS 203's check:
//! nothing between the payer and the payee can substitute the key. The memo crate
//! derives the encapsulation seed and the outgoing secret from that one index, wipes
//! them, and binds the memo's keys to the note's commitment to the bundle's owner,
//! which it computes.

use orbinum_keys::address::{Address, Bundle};
use orbinum_memo::handshake;

use super::note::note;
use super::sealed::Sealed;
use super::to_json::to_json;
use crate::api::error::{err, Error, Result};
use crate::api::hash::hasher;
use crate::api::keys::root;

pub fn seal_handshake(
    root_bytes: &[u8],
    account_index: u32,
    index: u64,
    address: &str,
    bundle_hex: &str,
    note_str: &str,
) -> Result<String> {
    let r = root(root_bytes)?;
    let bundle_bytes = hex::decode(bundle_hex.strip_prefix("0x").unwrap_or(bundle_hex))
        .map_err(|_| Error("bundle: not hex".into()))?;
    let bundle = Bundle::from_bytes(&bundle_bytes).map_err(|e| err("bundle", e))?;
    let address = Address::decode(address).map_err(|e| err("address", e))?;
    if !address.matches(&bundle) {
        return Err(Error("bundle: does not hash to the address".into()));
    }
    let plain = note(note_str)?;
    let (memo, ck) = handshake::seal(hasher(), &r, account_index, index, &bundle, &plain)
        .ok_or_else(|| Error("note: it has no commitment".into()))?;
    Ok(to_json(&Sealed {
        memo: hex::encode(memo),
        channel: hex::encode(&ck.0),
    }))
}
