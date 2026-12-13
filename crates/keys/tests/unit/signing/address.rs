//! `address`: the first 20 bytes of `SHAKE256(len ‖ label ‖ scheme ‖ pk)`, rebuilt here;
//! another scheme or key gives another address.

use orbinum_keys::signing::{address, ADDRESS_LABEL, ML_DSA_44};
use shake::{ExtendableOutput, Shake256, Update, XofReader};

#[test]
fn the_address_is_shake256_of_label_scheme_and_key() {
    let pk = [0x42u8; 1312];
    let mut xof = Shake256::default();
    xof.update(&[ADDRESS_LABEL.len() as u8]);
    xof.update(ADDRESS_LABEL);
    xof.update(&[ML_DSA_44]);
    xof.update(&pk);
    let mut hash = [0u8; 20];
    xof.finalize_xof().read(&mut hash);
    assert_eq!(address(ML_DSA_44, &pk), hash);
}

#[test]
fn another_scheme_or_key_gives_another_address() {
    let pk = [0x42u8; 1312];
    let mut other = pk;
    other[1311] ^= 1;
    assert_ne!(address(ML_DSA_44, &pk), address(0x02, &pk));
    assert_ne!(address(ML_DSA_44, &pk), address(ML_DSA_44, &other));
}
