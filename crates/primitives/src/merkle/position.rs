//! `position`: the leaf index an authentication path starts from, bit `l` its step
//! `l`'s `right`.

use super::path_step::PathStep;

pub fn position(path: &[PathStep]) -> u32 {
    path.iter()
        .enumerate()
        .fold(0, |pos, (l, s)| pos | (u32::from(s.right) << l))
}
