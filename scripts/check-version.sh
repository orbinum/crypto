#!/usr/bin/env bash
# The version is declared once, in [workspace.package] of Cargo.toml; every crate inherits
# it. This checks that the npm package carries the same version, and prints it.
# With --release, it also requires the CHANGELOG section of that version, which becomes
# the release notes.
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["workspace"]["package"]["version"])')
npm=$(python3 -c 'import json; print(json.load(open("crates/wasm/npm/package.json"))["version"])')

if [ "$version" != "$npm" ]; then
  echo "::error::Cargo.toml declares $version but crates/wasm/npm/package.json declares $npm." >&2
  exit 1
fi

if [ "${1:-}" = "--release" ] && ! grep -q "^## \[$version\]" CHANGELOG.md; then
  echo "::error::CHANGELOG.md has no '## [$version]' section. Rename '## [Unreleased]' to '## [$version] - $(date +%F)' before releasing." >&2
  exit 1
fi

echo "$version"
