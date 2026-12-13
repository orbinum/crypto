//! `ShapeChange`: one change of a proof's shape, by name.

use orbinum_air::config::Proof;

pub type ShapeChange = (&'static str, fn(&mut Proof));
