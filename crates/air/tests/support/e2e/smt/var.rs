//! `Var`: an unknown of the unrolled constraints, a trace cell (`Cell`) or a public
//! value (`Pv`); `name` is its SMT-LIB symbol.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Var {
    Cell { row: usize, col: usize },
    Pv(usize),
}

impl Var {
    pub fn name(self) -> String {
        match self {
            Var::Cell { row, col } => format!("c{row}_{col}"),
            Var::Pv(i) => format!("p{i}"),
        }
    }
}
