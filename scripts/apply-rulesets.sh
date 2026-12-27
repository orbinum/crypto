#!/usr/bin/env bash
# Applies .github/rulesets/*.json to the GitHub repository: creates each ruleset, or
# updates the one with the same name. Then sets the `npm-release` environment, which only
# `v*` tags may deploy to: the npm trusted publisher names it, so only a release run
# publishes. Needs `gh` signed in as a repository admin.
#
#     scripts/apply-rulesets.sh [owner/repo]      # default: orbinum/crypto
#
# Rulesets live on GitHub, not in git: these files are their source, and this script is
# how a change to them takes effect. Read them back with
# `gh api repos/<owner/repo>/rulesets` after any change made in the web UI.
set -euo pipefail
cd "$(dirname "$0")/.."
repo="${1:-orbinum/crypto}"

for file in .github/rulesets/*.json; do
  name=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["name"])' "$file")
  id=$(gh api "repos/$repo/rulesets" --jq ".[] | select(.name == \"$name\") | .id")
  if [ -n "$id" ]; then
    gh api -X PUT "repos/$repo/rulesets/$id" --input "$file" >/dev/null
    echo "updated  $name ($id)"
  else
    gh api -X POST "repos/$repo/rulesets" --input "$file" >/dev/null
    echo "created  $name"
  fi
done

gh api -X PUT "repos/$repo/environments/npm-release" --input - >/dev/null <<'JSON'
{"deployment_branch_policy": {"protected_branches": false, "custom_branch_policies": true}}
JSON
policies="repos/$repo/environments/npm-release/deployment-branch-policies"
if [ -z "$(gh api "$policies" --jq '.branch_policies[] | select(.type == "tag" and .name == "v*") | .id')" ]; then
  gh api -X POST "$policies" -f name='v*' -f type=tag >/dev/null
fi
echo "set      environment npm-release (v* tags only)"
