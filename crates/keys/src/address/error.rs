//! `AddressError`: why a bundle or an address was refused: not bech32m (`Encoding`),
//! another prefix, an unknown version, the wrong length, text that is not the
//! address's one encoding (`NonCanonical`: padding bits set, or a padding character
//! more), an owner that is not a canonical digest, or an X-Wing key failing FIPS 203
//! §7.2.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressError {
    Encoding,
    WrongPrefix,
    UnknownVersion,
    WrongLength,
    NonCanonical,
    NonCanonicalOwner,
    InvalidKemKey,
}
