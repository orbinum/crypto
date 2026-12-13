//! `Format`: a memo's format, `Tagged` or `Handshake`, as `format_of` reads it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Tagged,
    Handshake,
}
