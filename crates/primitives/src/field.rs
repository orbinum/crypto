//! `F`: the protocol's field, KoalaBear (p = 2^31 − 2^24 + 1). Every digest, limb,
//! tag and round constant is an element of it.

use p3_koala_bear::KoalaBear;

pub type F = KoalaBear;
