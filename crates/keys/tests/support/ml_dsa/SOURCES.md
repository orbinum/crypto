# ML-DSA-44 known-answer vectors

The ML-DSA-44 cases of two public suites, reduced to the interfaces Orbinum uses
(`tests/e2e/ml_dsa_kat.rs`): key generation from a seed, and signing and verification
over the external, pure interface with a context. Pre-hash and external-μ cases are left
out, as are the other parameter sets.

| File | Source | Cases |
|---|---|---|
| `acvp_keygen.json` | [usnistgov/ACVP-Server](https://github.com/usnistgov/ACVP-Server) `gen-val/json-files/ML-DSA-keyGen-FIPS204/internalProjection.json` | 25 |
| `acvp_siggen.json` | ACVP-Server `ML-DSA-sigGen-FIPS204/internalProjection.json`, groups `external`/`pure` (deterministic ones with `rnd` = 0) | 30 |
| `acvp_sigver.json` | ACVP-Server `ML-DSA-sigVer-FIPS204/internalProjection.json`, groups `external`/`pure` | 15 |
| `wycheproof_sign_seed.json` | [C2SP/wycheproof](https://github.com/C2SP/wycheproof) `testvectors_v1/mldsa_44_sign_seed_test.json`, cases with a message (`rnd` = 0 unless given) | 78 |
| `wycheproof_verify.json` | Wycheproof `testvectors_v1/mldsa_44_verify_test.json` | 180 |

Taken from ACVP-Server at `3adf0837732eab0f801b387692b2db2166687208` and Wycheproof at
`cb2308fa39a7451e03405ef4796d62dc9924d82d`. ACVP-Server is a work of the US government;
Wycheproof is under the Apache License 2.0.
