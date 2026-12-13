//! `Perm`: Plonky3's Poseidon1 permutation over KoalaBear at width `WIDTH`, the type
//! `Hasher` holds and the AIR instantiates from `constants`.

use p3_koala_bear::Poseidon1KoalaBear;

use super::params::WIDTH;

pub type Perm = Poseidon1KoalaBear<WIDTH>;
