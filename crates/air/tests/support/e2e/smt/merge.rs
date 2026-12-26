//! `Merge`: what the simplest constraints settle before any solver runs. `x − y = 0`
//! makes two variables one (`union`), and `a·x + c = 0` fixes one (`fix`). Every
//! variable lies in [0, p), so a field equality between two of them is an integer one.
//! `resolve`: a variable as its class's representative or its fixed value. A class
//! fixed to two values means the constraints have no solution: `union` and `fix`
//! panic. `settled`: every variable merged into another or fixed.

use std::collections::HashMap;

use orbinum_primitives::F;

use super::poly::Poly;
use super::var::Var;

#[derive(Default)]
pub struct Merge {
    parent: HashMap<Var, Var>,
    fixed: HashMap<Var, F>,
}

impl Merge {
    pub fn find(&self, mut v: Var) -> Var {
        while let Some(&p) = self.parent.get(&v) {
            v = p;
        }
        v
    }

    pub fn value(&self, v: Var) -> Option<F> {
        self.fixed.get(&self.find(v)).copied()
    }

    pub fn resolve(&self, v: Var) -> Poly {
        let r = self.find(v);
        match self.fixed.get(&r) {
            Some(&c) => Poly::constant(c),
            None => Poly::var(r),
        }
    }

    pub fn union(&mut self, a: Var, b: Var) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        let (keep, gone) = if ra < rb { (ra, rb) } else { (rb, ra) };
        if let Some(c) = self.fixed.remove(&gone) {
            self.fix(keep, c);
        }
        self.parent.insert(gone, keep);
        true
    }

    pub fn settled(&self) -> impl Iterator<Item = Var> + '_ {
        self.parent.keys().chain(self.fixed.keys()).copied()
    }

    pub fn fix(&mut self, v: Var, c: F) -> bool {
        let r = self.find(v);
        match self.fixed.get(&r) {
            Some(&old) => {
                assert_eq!(old, c, "{} is fixed to two values", r.name());
                false
            }
            None => {
                self.fixed.insert(r, c);
                true
            }
        }
    }
}
