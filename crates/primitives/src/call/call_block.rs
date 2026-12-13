//! `call_block`: `[CALL, index, 0…]`; `index` must be a canonical field element
//! (`Error::CallIndexOutOfRange` otherwise).

use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::digest::{Digest, DIGEST_ELEMS};
use crate::error::Error;
use crate::field::F;
use crate::tags;

pub fn call_block(index: u32) -> Result<Digest, Error> {
    if index >= F::ORDER_U32 {
        return Err(Error::CallIndexOutOfRange);
    }
    let mut b = [F::ZERO; DIGEST_ELEMS];
    b[0] = F::from_u32(tags::CALL);
    b[1] = F::from_u32(index);
    Ok(b)
}
