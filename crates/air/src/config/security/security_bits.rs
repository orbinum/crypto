//! `SecurityBits`: an AIR's soundness under some settings, in bits: `proven`
//! (round-by-round, the better of the unique- and list-decoding bounds) and
//! `conjectured`.

#[derive(Clone, Copy, Debug)]
pub struct SecurityBits {
    pub proven: usize,
    pub conjectured: usize,
}
