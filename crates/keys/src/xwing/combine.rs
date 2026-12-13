//! `combine`: the other piece both sides share, the SHA3-256 combiner with X-Wing's
//! label, `SHA3-256(ss_M ‖ ss_X ‖ ct_X ‖ pk_X ‖ "\./" "/^\")`.

use sha3::{Digest as _, Sha3_256};

use super::sizes::SHARED_SECRET_BYTES;

const LABEL: &[u8; 6] = b"\\.//^\\";

pub(super) fn combine(
    ss_m: &[u8],
    ss_x: &[u8; 32],
    ct_x: &[u8; 32],
    pk_x: &[u8; 32],
) -> [u8; SHARED_SECRET_BYTES] {
    let mut h = Sha3_256::new();
    sha3::Digest::update(&mut h, ss_m);
    sha3::Digest::update(&mut h, ss_x);
    sha3::Digest::update(&mut h, ct_x);
    sha3::Digest::update(&mut h, pk_x);
    sha3::Digest::update(&mut h, LABEL);
    h.finalize().into()
}
