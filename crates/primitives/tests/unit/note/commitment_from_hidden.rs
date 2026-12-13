//! `commitment_from_hidden` is `C(header, hidden)`: it binds the value, the asset and
//! the hidden owner, and refuses an asset at p.

use orbinum_primitives::{note, Error, Hasher, F};
use p3_field::PrimeField32;

use crate::support::Rng;

#[test]
fn the_compression_of_header_and_hidden_owner() {
    let h = Hasher::new();
    let hidden = Rng(800).digest();
    assert_eq!(
        note::commitment_from_hidden(&h, 42, 3, &hidden),
        Ok(h.compress(&note::header(42, 3).unwrap(), &hidden))
    );
}

#[test]
fn value_asset_and_owner_bind() {
    let h = Hasher::new();
    let mut rng = Rng(801);
    let (hidden, other) = (rng.digest(), rng.digest());
    let cm = note::commitment_from_hidden(&h, 42, 3, &hidden).unwrap();
    assert_ne!(
        note::commitment_from_hidden(&h, 43, 3, &hidden).unwrap(),
        cm
    );
    assert_ne!(
        note::commitment_from_hidden(&h, 42, 4, &hidden).unwrap(),
        cm
    );
    assert_ne!(note::commitment_from_hidden(&h, 42, 3, &other).unwrap(), cm);
}

#[test]
fn an_asset_at_p_is_refused() {
    let h = Hasher::new();
    let hidden = Rng(802).digest();
    assert_eq!(
        note::commitment_from_hidden(&h, 1, F::ORDER_U32, &hidden),
        Err(Error::AssetOutOfRange)
    );
}
