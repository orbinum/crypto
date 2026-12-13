//! `join`: hex lines concatenated and decoded into their bytes.

pub fn join(lines: &[&str]) -> Vec<u8> {
    hex::decode(lines.concat()).unwrap()
}
