#!/usr/bin/env bash
set -euo pipefail

base=$(cat .github/release-base)
git merge-base --is-ancestor "$base" HEAD
version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["workspace"]["package"]["version"])')

# Anchor the current workspace version at the last revision included in a release.
tag="bevy-vello-base-v$version"
git tag "$tag" "$base"
trap 'git tag -d "$tag" >/dev/null' EXIT
next=$(git-cliff --config .config/cliff.toml --offline --tag-pattern '^bevy-vello-base-v' --unreleased --bumped-version)
next=${next#bevy-vello-base-v}
if [[ "$next" == "$version" ]]; then
    exit 0
fi

release-plz set-version "$next"
python3 .github/scripts/version-changelog.py "$version" "$next" "$base"
# Capture what the PR actually included, even if more changes land before merge.
git rev-parse HEAD > .github/release-base
echo "version=$next" >> "$GITHUB_OUTPUT"
