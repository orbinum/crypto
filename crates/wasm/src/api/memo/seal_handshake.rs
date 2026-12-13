//! `seal_handshake`: a note (`NoteJson`) sealed in the account's `index`-th handshake,
//! as `Sealed`. It takes the recipient's `orbpq1` address and bundle and refuses a
//! bundle that does not hash to the address, or whose key fails FIPS 203's check:
//! nothing between the payer and the payee can substitute the key.

use orbinum_keys::address::{Address, Bundle};
use orbinum_memo::{account, handshake};
use orbinum_primitives::digest_to_bytes;

use super::note::note;
use super::sealed::Sealed;
use super::to_json::to_json;
use crate::api::error::{err, Error, Result};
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
        .map_err(|e| err("bundle", e))?;
    let bundle = Bundle::from_bytes(&bundle_bytes).map_err(|e| err("bundle", e))?;
    let address = Address::decode(address).map_err(|e| err("address", e))?;
    if !address.matches(&bundle) {
        return Err(Error("bundle: does not hash to the address".into()));
    }
    let eseed = r.encapsulation_seed(account_index, index, &bundle.kem);
    let out = account::outgoing_secret(&r, account_index, index);
    let (memo, ck) = handshake::seal(
        &bundle.kem,
        &digest_to_bytes(&bundle.owner),
        &eseed,
        &out,
        &note(note_str)?,
    );
    Ok(to_json(&Sealed {
        memo: hex::encode(memo),
        channel: hex::encode(ck.0),
    }))
}
