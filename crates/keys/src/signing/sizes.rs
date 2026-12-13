//! The byte lengths of ML-DSA-44's seed, keys and signatures (FIPS 204, Table 2), of
//! the randomness one signature takes, of an address and an account, and the most
//! bytes the runtime's `Verify` hands an extrinsic signature (a longer signing payload is
//! replaced by its blake2_256).

pub const SEED_BYTES: usize = 32;
pub const PUBLIC_KEY_BYTES: usize = 1312;
pub const SIGNATURE_BYTES: usize = 2420;
pub const RANDOMNESS_BYTES: usize = 32;
pub const ADDRESS_BYTES: usize = 20;
pub const ACCOUNT_ID_BYTES: usize = 32;
pub const MAX_PAYLOAD_BYTES: usize = 256;
