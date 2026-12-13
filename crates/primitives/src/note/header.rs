//! `header = [NOTE, v0..v4, asset, 0]`; the asset id must be a canonical field
//! element (`Error::AssetOutOfRange` otherwise).

use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::digest::{Digest, DIGEST_ELEMS};
use crate::error::Error;
use crate::field::F;
use crate::tags;
use crate::value::limbs;

pub fn header(value: u128, asset: u32) -> Result<Digest, Error> {
    if asset >= F::ORDER_U32 {
        return Err(Error::AssetOutOfRange);
    }
    let l = limbs(value);
    let mut h = [F::ZERO; DIGEST_ELEMS];
    h[..7].copy_from_slice(&[
        F::from_u32(tags::NOTE),
        l[0],
        l[1],
        l[2],
        l[3],
        l[4],
        F::from_u32(asset),
    ]);
    Ok(h)
}
