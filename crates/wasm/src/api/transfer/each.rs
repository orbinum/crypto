//! `each`: `f` over every item, stopping at the first error.

use crate::api::error::Result;

pub fn each<T, U>(items: &[T], f: impl Fn(&T) -> Result<U>) -> Result<Vec<U>> {
    items.iter().map(f).collect()
}
