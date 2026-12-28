//! `cut`: the next `N` bytes of `data` from `*at`, padded with zeros past its end, and `*at`
//! moved past them, so a target reads fixed-size parts from an input of any length.

pub fn cut<const N: usize>(data: &[u8], at: &mut usize) -> [u8; N] {
    let mut out = [0u8; N];
    let from = (*at).min(data.len());
    let to = (*at + N).min(data.len());
    out[..to - from].copy_from_slice(&data[from..to]);
    *at += N;
    out
}
