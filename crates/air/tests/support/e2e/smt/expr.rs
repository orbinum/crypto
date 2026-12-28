//! `Expr`: an SMT-LIB term or formula over the encoded variables, with the variables
//! it reads, so a check can pick the hypotheses connected to it. `limbs` is the integer
//! that limbs of `LIMB_BITS` bits each spell, least significant first.

use std::collections::BTreeSet;

use orbinum_primitives::value::LIMB_BITS;

use super::term::num;
use super::var::Var;

#[derive(Clone, Debug)]
pub struct Expr {
    pub smt: String,
    pub vars: BTreeSet<Var>,
}

impl Expr {
    pub fn num(v: i128) -> Self {
        Self {
            smt: num(v),
            vars: BTreeSet::new(),
        }
    }

    fn op(name: &str, xs: impl IntoIterator<Item = Expr>, empty: &str) -> Self {
        let xs: Vec<Expr> = xs.into_iter().collect();
        match xs.len() {
            0 => Self {
                smt: empty.into(),
                vars: BTreeSet::new(),
            },
            1 => xs.into_iter().next().unwrap(),
            _ => Self {
                smt: format!(
                    "({name} {})",
                    xs.iter()
                        .map(|x| x.smt.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                ),
                vars: xs.iter().flat_map(|x| x.vars.clone()).collect(),
            },
        }
    }

    fn bin(name: &str, a: &Expr, b: &Expr) -> Self {
        Self {
            smt: format!("({name} {} {})", a.smt, b.smt),
            vars: a.vars.union(&b.vars).copied().collect(),
        }
    }

    pub fn and(xs: impl IntoIterator<Item = Expr>) -> Self {
        Self::op("and", xs, "true")
    }

    pub fn or(xs: impl IntoIterator<Item = Expr>) -> Self {
        Self::op("or", xs, "false")
    }

    pub fn not(&self) -> Self {
        Self {
            smt: format!("(not {})", self.smt),
            vars: self.vars.clone(),
        }
    }

    pub fn implies(&self, o: &Expr) -> Self {
        Self::bin("=>", self, o)
    }

    pub fn eq(&self, o: &Expr) -> Self {
        Self::bin("=", self, o)
    }

    pub fn lt(&self, o: &Expr) -> Self {
        Self::bin("<", self, o)
    }

    pub fn sum(xs: impl IntoIterator<Item = (i128, Expr)>) -> Self {
        let terms = xs.into_iter().map(|(c, x)| {
            if c == 1 {
                x
            } else {
                Self {
                    smt: format!("(* {} {})", num(c), x.smt),
                    vars: x.vars,
                }
            }
        });
        Self::op("+", terms, "0")
    }

    pub fn limbs(xs: impl IntoIterator<Item = Expr>) -> Self {
        Self::sum(
            xs.into_iter()
                .enumerate()
                .map(|(k, x)| (1i128 << (LIMB_BITS * k), x)),
        )
    }
}
