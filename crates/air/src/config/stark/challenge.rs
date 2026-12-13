//! `Challenge`: the degree-5 extension of KoalaBear, the trinomial `X^5 + X^2 − 1`
//! (`EXT_DEGREE`), that FRI draws its challenges from.

use p3_field::extension::QuinticTrinomialExtensionField;

use orbinum_primitives::F;

pub type Challenge = QuinticTrinomialExtensionField<F>;
