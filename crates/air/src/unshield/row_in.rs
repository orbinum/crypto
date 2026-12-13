//! `row_in`: the row permutation `p` reads its input on, `2p`.

pub const fn row_in(p: usize) -> usize {
    2 * p
}
