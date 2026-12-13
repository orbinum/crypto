//! `Source`: where the 12 values `output_is` compares a row's output with start: a
//! register column (`Register`) or a public value (`Public`).

pub enum Source {
    Register(usize),
    Public(usize),
}
