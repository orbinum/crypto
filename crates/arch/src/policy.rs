//! What the rules allow per crate, by the crate's directory name under `crates/`.
//!
//! `LAYERS`: per crate, every top-level module of its `src/` and its rank; a layer imports
//! only from layers of a lower rank. A layer missing here is a violation, so a new one is
//! ranked on purpose.
//!
//! `UNSAFE_ALLOWED`: the crates whose `lib.rs` need not forbid `unsafe`: `wasm`, whose
//! `wasm-bindgen` exports expand to `unsafe` glue.
//!
//! `UNIT_TEST_EXEMPT`: source paths (a prefix inside the crate) that need no unit test,
//! with the crate: `wasm`'s `src/bindings/`, which only run inside wasm (a `JsError` panics
//! anywhere else). They forward to `src/api/`, which is unit-tested, and the npm package's
//! own tests run them.

pub const LAYERS: &[(&str, &[(&str, u8)])] = &[
    (
        "primitives",
        &[
            ("field", 1),
            ("tags", 1),
            ("error", 1),
            ("round_constants", 1),
            ("digest", 2),
            ("value", 2),
            ("hasher", 3),
            ("note", 4),
            ("call", 4),
            ("merkle", 4),
        ],
    ),
    (
        "keys",
        &[("xwing", 1), ("signing", 1), ("address", 2), ("derive", 2)],
    ),
    (
        "memo",
        &[
            ("layout", 1),
            ("kdf", 2),
            ("aead", 2),
            ("plaintext", 2),
            ("channel", 3),
            ("handshake", 4),
            ("tagged", 4),
            ("account", 4),
        ],
    ),
    (
        "air",
        &[
            ("config", 1),
            ("common", 2),
            ("unshield", 3),
            ("transfer", 3),
            ("samples", 4),
        ],
    ),
    ("wasm", &[("api", 1), ("bindings", 2)]),
    (
        "arch",
        &[("policy", 1), ("source", 1), ("rules", 2), ("check", 3)],
    ),
];

pub const UNSAFE_ALLOWED: &[&str] = &["wasm"];

pub const UNIT_TEST_EXEMPT: &[(&str, &str)] = &[("wasm", "src/bindings/")];
