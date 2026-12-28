//! Fixtures the fuzz targets share, built once per process: an honest proof of each kind
//! with its statement, and the memos, addresses and bundles `vectors/` pins with the keys
//! that open them. Mutating a fixture reaches past the first length check, where random
//! bytes never get.

pub mod fixtures;
