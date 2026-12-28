//! Unit tests of `config::stark`.
//!
//! ```text
//! config           bound to its AIR name and chain
//! prover_config    deterministic per entropy, randomizing, verifiable
//! verifier_config  public masking: it verifies, and never proves
//! seeds            equal only to equal seeds, printed without its bytes
//! prover_seeds     the hedged seeds: zeros refused, every input binding
//! transcript       the transcript's seed: every input binding, the chain last
//! ```

mod config;
mod prover_config;
mod prover_seeds;
mod seeds;
mod transcript;
mod verifier_config;
