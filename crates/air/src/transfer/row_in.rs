//! `row_in`: permutation `p` reads its input on row `2p`.

pub const fn row_in(p: usize) -> usize {
    2 * p
}
