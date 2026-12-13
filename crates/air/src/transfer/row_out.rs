//! `row_out`: permutation `p` gives its output on row `2p + 1`.

pub const fn row_out(p: usize) -> usize {
    2 * p + 1
}
