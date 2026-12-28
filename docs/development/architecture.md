# Architecture

The rules every crate of this workspace follows. They are the conventions of Orbinum's
TypeScript repositories (`wallet`, `wallet-sdk`, `ts-protocol`) carried over to Rust, and
[`orbinum-arch`](https://github.com/orbinum/rust-arch) enforces them over the crates
`arch.toml` lists: a rule that is not checked drifts. Install it with
`cargo install orbinum-arch --version 0.2.0 --locked` and run `orbinum-arch` at the root.

## Crate anatomy

Every crate has the same shape:

```
crates/<name>/
  Cargo.toml
  src/
    lib.rs              # the crate's barrel: its layer map
    <layer>/
      mod.rs            # the layer's barrel: what each file holds
      <file>.rs         # one responsibility
  tests/
    unit/
      main.rs           # one test binary: the unit tests
      <layer>/
        mod.rs
        <file>.rs       # mirrors src/<layer>/<file>.rs
    e2e/
      main.rs           # one test binary: whole flows across layers and crates
      <flow>.rs
    support/            # shared fixtures, when the tests need any
  examples/             # measurements, run by hand
```

A small layer may be a single file at the root of `src/` (`src/<file>.rs`) instead of a
folder.

## The rules

**One comment per file: its header.** A file's only comment is its `//!` module
documentation, at the top. Whatever a reader needs about one item goes there, under the
item's name (`` `name`: … ``), and the code below carries no `///`, `//` or `/* */`.
Attributes (`#[allow]`, `#[cfg]`) are code, not comments. Test files follow the same rule.

**One file, one responsibility.** A file holds one public item: a function, or a type
with its `impl`s, or one table of constants that describe one thing together (a trace
layout, the domain tags, the sizes of a scheme). Private helpers that serve only that
item live with it. Anything with two public items becomes two files.

**Barrels hold no logic.** `lib.rs` and every `mod.rs` contain only their header,
attributes, `mod` declarations and `pub use` re-exports. The header is the map of the
folder: one line per file, saying what it holds.

**Layers point one way.** Inside a crate, layers build bottom-up and each imports only
from those below it (`arch.toml` holds each crate's ranking). Across crates, the
dependency graph is
`primitives → keys → memo → air → wasm`, with `air` depending on `primitives` only.
When a lower layer needs something from a higher one, the abstraction is in the wrong
place.

**The public API is the barrels'.** A consumer imports from the paths `lib.rs` exposes.
The node and `wallet-sdk` build against them, so a refactor keeps every public path; a
path removed is a breaking change and is written in the CHANGELOG.

**Tests mirror `src/` one to one.** `tests/unit/<layer>/<file>.rs` tests
`src/<layer>/<file>.rs` through the crate's public API, and every source file that holds
behaviour has one; a test file for a source file that does not exist fails the build.
Constant tables and barrels need none. `tests/e2e/` proves the pieces fit: a proof made by
the prover is accepted by the verifier, the wasm API round-trips, the vectors pinned in
`vectors/` still hold.

**No `unsafe`.** None of the crates needs it; `#![forbid(unsafe_code)]` keeps it that way
in every crate but `orbinum-wasm`, whose `wasm-bindgen` exports expand to `unsafe` glue
of their own.

## The crates and their layers

| Crate | Layers, bottom-up |
|---|---|
| `orbinum-primitives` | `field`, `round_constants`, `tags`, `error` → `digest`, `value` → `hasher` → `note`, `call`, `merkle` |
| `orbinum-keys` | `xwing` → `address`, `derive` |
| `orbinum-memo` | `layout` → `kdf`, `aead`, `plaintext` → `channel` → `handshake`, `tagged`, `account` |
| `orbinum-air` | `config` → `common` → `unshield`, `transfer` → `samples` (feature `samples`: honest witnesses for the node's tests) |
| `orbinum-wasm` | `api` → `bindings` |

## Checking

`scripts/check.sh` runs what "ready to commit" means: formatting, Clippy with warnings as
errors, every test (the architecture tests included), the `no_std` build of the crates
the runtime uses (`wasm32v1-none`) and the npm package build. The full list is in
[building and testing](building-and-testing.md).
