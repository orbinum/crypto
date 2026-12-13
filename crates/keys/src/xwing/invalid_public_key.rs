//! `InvalidPublicKey`: an encapsulation key refused on construction, its ML-KEM part
//! failing FIPS 203 §7.2.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidPublicKey;
