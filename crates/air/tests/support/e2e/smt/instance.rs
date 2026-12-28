//! `Instance`: one constraint on one row, as the factors of its top-level product
//! (a selector, a gate, the factors of a bit or carry check). It holds when some
//! factor is zero.

use super::poly::Poly;

#[derive(Clone, Debug)]
pub struct Instance {
    pub constraint: usize,
    pub row: usize,
    pub factors: Vec<Poly>,
}
