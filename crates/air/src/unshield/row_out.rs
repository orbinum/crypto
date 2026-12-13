//! `row_out`: the row permutation `p` gives its output on, `2p + 1`.

pub const fn row_out(p: usize) -> usize {
    2 * p + 1
}
