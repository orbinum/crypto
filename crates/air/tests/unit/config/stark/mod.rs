//! Unit tests of `config::stark`.
//!
//! ```text
//! config         the configuration of some seeds: deterministic, randomizing, verifiable,
//!                bound to its AIR name and chain
//! prover_seeds   the hedged seeds: zeros refused, every input binding
//! transcript     the transcript's seed: every input binding, the chain last
//! ```

mod config;
mod prover_seeds;
mod transcript;
