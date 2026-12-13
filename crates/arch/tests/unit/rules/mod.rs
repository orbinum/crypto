//! Unit tests of `rules`, each on files that follow the rule and files that break it.
//!
//! ```text
//! violation        display
//! header           present, missing
//! comments         every kind of comment, and literals that only look like one
//! barrels          declarations pass, items do not
//! responsibility   one public item, constants, private helpers, two items
//! layers           lower layers, the same layer, higher layers, the root, unranked
//! mirror           orphans, missing tests, exemptions, tables without behaviour
//! forbid_unsafe    present, missing
//! test_layout      both binaries, a loose test file
//! ```

mod barrels;
mod comments;
mod forbid_unsafe;
mod header;
mod layers;
mod mirror;
mod responsibility;
mod test_layout;
mod violation;
