# CI, releases and repository protection

## Versioning

One version covers the whole repository. It is declared in `[workspace.package]` of
`Cargo.toml`; every crate inherits it, and `crates/wasm/npm/package.json` must carry the
same one (`scripts/check-version.sh` checks this, and so do CI and `scripts/check.sh`).

Semantic versioning, read for a STARK:
- Until 1.0, a minor version may break.
- Any change to an AIR, `PARAMS`, a primitive, a key derivation or a memo format changes
  what the node accepts or what a wallet can open. Such a change is **breaking** and is
  marked so in the CHANGELOG.
- Consumers pin the exact version (see [consumers](../integration/consumers.md)).

[`CHANGELOG.md`](../../CHANGELOG.md) follows Keep a Changelog. Work lands under
`## [Unreleased]`, and the section of a version becomes its release notes.

## CI (`.github/workflows/ci.yml`)

CI runs on every pull request to `main` and every push to `main`:

| Job | Checks |
|---|---|
| Changes | whether anything beyond documentation (`*.md` files, `docs/`) changed; if not, every job below but the last is skipped |
| Format | `cargo fmt --check` |
| Version | Cargo and npm declare one version |
| Architecture | `orbinum-arch` 0.2.0 over the crates `arch.toml` lists |
| Clippy | every target and feature, warnings as errors |
| Test | every test in release, including the vectors, then the pinned proofs, the soundness recalculation and the SMT check |
| no_std (runtime) | the crates the runtime builds, for `wasm32v1-none` |
| Build package | builds `@orbinum/crypto`, loads it in Node against the memo vectors, packs it and uploads the tarball, the wasm and their checksums. It publishes nothing. |
| Dependencies | `cargo deny check`: advisories, licences, bans and sources, as [`deny.toml`](../../deny.toml) sets them |
| **All Checks Passed** | the result of every job above, green when only documentation changed; the one status `main` requires |

Three more workflows run outside `All Checks Passed`:
- `fuzz.yml`: every fuzz target, two minutes on each pull request and twenty every night;
- `necessity.yml`: the constraint-necessity tests, one AIR per job, on the latest commit
  of a pull request or push to `main` that changes the AIRs, the primitives, the p3-air
  patch, the lockfile or the test, and on demand;
- `sanitizers.yml`: every crate's tests under AddressSanitizer, on nightly, when the code or
  the lockfile changes, and on demand.

- The toolchain is the one `rust-toolchain.toml` pins, installed by `rustup`; the fuzz and
  sanitizer jobs alone use nightly.
- Every third-party action is pinned to a commit SHA, with its version in a comment.
- Dependabot proposes updates to the actions and to the crates. It skips `p3-*` and
  `wasm-bindgen`, which are pinned on purpose.

## Releasing (`.github/workflows/release.yml`)

A release is a version bump that passed CI on `main`, then tagged:

1. On a branch, bump `version` in `Cargo.toml` and in `crates/wasm/npm/package.json`.
2. Rename `## [Unreleased]` in the CHANGELOG to `## [X.Y.Z] - YYYY-MM-DD`.
3. Merge the pull request into `main` and wait for CI to pass there.
4. A maintainer tags that commit, which starts the release:

   ```sh
   git checkout main && git pull
   git tag -s vX.Y.Z -m "vX.Y.Z"
   git push origin vX.Y.Z
   ```

```
Push to main:  CI: Format · Version · Architecture · Clippy · Test · no_std · Build package · Dependencies
                     └─ All Checks Passed
Tag vX.Y.Z:    Release: 1. Verify the tag ─▶ 2. GitHub release ─▶ 3. npm publish
```

A push to `main` without a tag releases nothing. The release stages:
1. **Verify the tag.** It must be the version that Cargo and npm declare, with its CHANGELOG
   section, on a commit of `main` whose CI passed. Nothing is published otherwise.
2. **GitHub release.**
   - Takes the package from that CI run; it does not rebuild it.
   - Verifies the checksums and attests the build provenance of the assets.
   - Creates the GitHub release, with the CHANGELOG section, how to pin the crates and the
     p3-air patch, the npm tarball, the wasm and their checksums.
3. **npm publish.**
   - Runs in the `npm-release` environment, which only `v*` tags may deploy to.
   - Takes the package from the CI run and checks that the GitHub release holds the same
     bytes, so npm gets what CI built even if a release asset was replaced since.
   - Publishes it as `@orbinum/crypto`, with provenance.
   - It runs only after the GitHub release exists, so npm never gets a version that is
     not on GitHub.

Things to know:
- **Retries.** If the tag was pushed before CI passed, use "Re-run all jobs" once it is
  green. After any other failure, "Re-run failed jobs": if only npm failed, the retry
  publishes to npm alone. CI keeps the package for 30 days, so release within them.
- **Tags never move.** A `v*` tag cannot be moved or deleted, so check the version and the
  commit before pushing it. One pushed by mistake is left behind: release a new version.
- **npm.** Publishing uses trusted publishing: on npmjs.com, `@orbinum/crypto` trusts
  the workflow `release.yml` of `orbinum/crypto` in the environment `npm-release`, with
  `npm publish` allowed, and the provenance is signed by the run. The environment admits
  only `v*` tags (`scripts/apply-rulesets.sh` sets it), so a `release.yml` pushed on any
  other branch or tag cannot publish. The workflow reads no npm token, so no secret can
  publish around the environment. Without `npm publish` allowed, npm
  would only stage each version until a maintainer approves it. npm never takes the same
  version twice, so a release with a bad package is fixed with a new version.
- **Attestations.** Check a release asset with `gh attestation verify <file> -R
  orbinum/crypto --signer-workflow orbinum/crypto/.github/workflows/release.yml
  --source-ref refs/tags/vX.Y.Z`. With `-R` alone, an attestation made by a workflow on any
  branch of the repository passes.

## Repository protection (`.github/rulesets/`)

The rulesets live on GitHub. These JSON files are their source, and
`scripts/apply-rulesets.sh [owner/repo]` creates or updates them through the API. That
needs `gh` signed in as a repository admin.

| Ruleset | Applies to | Rules |
|---|---|---|
| `main` | the default branch | pull request required; `All Checks Passed` required and the branch up to date; review threads resolved; linear history (squash or rebase); no force push; no deletion; organization owners may bypass it and push to `main` directly |
| `release-tags` | `refs/tags/v*` | a release tag, once created, is never moved or deleted; no bypass |
| `tag-creation` | every tag | only maintainers and admins create tags |

The same script sets the `npm-release` environment: only `v*` tags may deploy to it.

- The `main` ruleset requires 0 approvals, so a single maintainer can merge their own pull
  request once CI passes. Raise `required_approving_review_count` when the team grows.
- `tag-creation` is a ruleset of its own because its bypass, for maintainers and admins,
  must not reach the rules of `release-tags`. It also stops workflows from creating tags,
  so a release starts from a tag pushed by hand.
- The rulesets only enforce anything once they are applied. After a change in the web UI,
  read them back with `gh api repos/<owner/repo>/rulesets` and update the JSON to match.
