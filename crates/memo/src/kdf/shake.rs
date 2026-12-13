//! `kdf`: `N` bytes of `SHAKE256(len(label) ‖ label ‖ parts…)`. The file is `shake`
//! because a `kdf` inside `kdf` is clippy's `module_inception`.

use shake::{ExtendableOutput, Shake256, Update, XofReader};

pub fn kdf<const N: usize>(label: &[u8], parts: &[&[u8]]) -> [u8; N] {
    let mut xof = Shake256::default();
    xof.update(&[label.len() as u8]);
    xof.update(label);
    for p in parts {
        xof.update(p);
    }
    let mut out = [0u8; N];
    xof.finalize_xof().read(&mut out);
    out
}
