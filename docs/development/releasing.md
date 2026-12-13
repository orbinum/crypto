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
| Format | `cargo fmt --check` |
| Version | Cargo and npm declare one version |
| Clippy | every target and feature, warnings as errors |
| Test | every test in release, including the architecture tests and the vectors, then the pinned proofs |
| no_std (runtime) | the crates the runtime builds, for `wasm32v1-none` |
| Build package | builds `@orbinum/crypto`, packs it and uploads the tarball, the wasm and their checksums. It publishes nothing. |
| Dependencies | `cargo deny check`: advisories, licences, bans and sources, as [`deny.toml`](../../deny.toml) sets them |
| **All Checks Passed** | the result of every job above; the one status `main` requires |

- The toolchain is the one `rust-toolchain.toml` pins, installed by `rustup`.
- Every third-party action is pinned to a commit SHA, with its version in a comment.
- Dependabot proposes updates to the actions and to the crates. It skips `p3-*` and
  `wasm-bindgen`, which are pinned on purpose.

## Releasing (`.github/workflows/release.yml`)

A release is a version bump that passed CI:

1. On a branch, bump `version` in `Cargo.toml` and in `crates/wasm/npm/package.json`.
2. Rename `## [Unreleased]` in the CHANGELOG to `## [X.Y.Z] - YYYY-MM-DD`.
3. Merge the pull request into `main`.

A push to `main` goes through two workflows, each stage only after the one before it
passed:

```
CI:       Format · Version · Clippy · Test · no_std · Build package · Dependencies
            └─ All Checks Passed
Release:  1. Verify version ─▶ 2. GitHub release ─▶ 3. npm publish
```

If any CI job fails, the release does not start. The release stages:
1. **Verify version.**
   - Reads the version. If it already has a GitHub release and is already on npm, the
     release ends here, green. That is why a commit that does not bump the version
     releases nothing.
   - Otherwise it requires the CHANGELOG section of that version and a CI run that
     passed on this commit.
2. **GitHub release.**
   - Takes the package from that CI run; it does not rebuild it.
   - Verifies the checksums and attests the build provenance of the assets.
   - Creates the annotated tag `vX.Y.Z` on the tested commit and the GitHub release,
     with the CHANGELOG section, how to pin the crates and the p3-air patch, the npm
     tarball, the wasm and their checksums.
3. **npm publish.**
   - Downloads the tarball from the GitHub release and checks its checksum.
   - Publishes it as `@orbinum/crypto`, with provenance.
   - It runs only after the GitHub release exists, so npm never gets a version that is
     not on GitHub.

Things to know:
- **Retries.** A failed release can be finished with "Run workflow" on `main`, once CI
  has passed on that commit. Stages already done are skipped: if only npm failed, the
  retry publishes to npm alone.
- **Tags never move.** If `vX.Y.Z` exists on another commit, the release fails: bump the
  version instead.
- **Before the first release.** As long as the version has no release and no CHANGELOG
  section, every push to `main` turns the release workflow red, as a reminder.
- **npm.** Publishing uses trusted publishing: on npmjs.com, `@orbinum/crypto` trusts
  the workflow `release.yml` of `orbinum/crypto`, with `npm publish` allowed, and the
  provenance is signed by the run. npm lets only a package that exists trust a workflow,
  so the first release publishes with the `NPM_TOKEN` secret; then the trusted publisher
  is set and the secret deleted, and no token is stored. Without `npm publish` allowed, npm
  would only stage each version until a maintainer approves it. npm never takes the same
  version twice, so a release with a bad package is fixed with a new version.

## Repository protection (`.github/rulesets/`)

The rulesets live on GitHub. These JSON files are their source, and
`scripts/apply-rulesets.sh [owner/repo]` creates or updates them through the API. That
needs `gh` signed in as a repository admin.

| Ruleset | Applies to | Rules |
|---|---|---|
| `main` | the default branch | pull request required; `All Checks Passed` required and the branch up to date; review threads resolved; linear history (squash or rebase); no force push; no deletion; organization owners may bypass it and push to `main` directly |
| `release-tags` | `refs/tags/v*` | a release tag, once created, is never moved or deleted; no bypass |

- The `main` ruleset requires 0 approvals, so a single maintainer can merge their own pull
  request once CI passes. Raise `required_approving_review_count` when the team grows.
- `release-tags` does not restrict who creates a tag: GitHub refuses the GitHub Actions
  app as a bypass actor in a repository ruleset, so a creation rule would also stop the
  release workflow. A `v*` tag pushed by hand gets no release unless it points at the
  commit the release workflow tests, and it can never be moved afterwards.
- The rulesets only enforce anything once they are applied. After a change in the web UI,
  read them back with `gh api repos/<owner/repo>/rulesets` and update the JSON to match.
