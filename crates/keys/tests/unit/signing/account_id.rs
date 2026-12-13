//! `account_id`: the key's address then twelve zero bytes, the runtime's
//! `[h160 ‖ 0x00×12]` account of that EVM address.

use orbinum_keys::signing::{account_id, address, ACCOUNT_SUFFIX, ML_DSA_44};

#[test]
fn the_account_is_the_address_then_the_evm_suffix() {
    let pk = [0x42u8; 1312];
    let id = account_id(ML_DSA_44, &pk);
    assert_eq!(id[..20], address(ML_DSA_44, &pk));
    assert_eq!(id[20..], ACCOUNT_SUFFIX);
    assert_eq!(ACCOUNT_SUFFIX, [0u8; 12]);
}
