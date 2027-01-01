#!/usr/bin/env bash
# Prints the version that the newest commit has to publish, or nothing. It is the newest one in
# CHANGELOG.md, until it has a tag. Needs all tags.
set -euo pipefail

version=$(sed -n 's/^## \([0-9][0-9.]*\) - .*/\1/p' CHANGELOG.md | sed -n 1p)
[ -n "$version" ] || { echo "Nothing to publish: CHANGELOG.md names no version." >&2; exit 0; }
[ -z "$(git tag --list "v$version")" ] || { echo "Nothing to publish: $version is out already." >&2; exit 0; }

built=$(sed -n '/^\[workspace\.package\]$/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)
if [ "$built" != "$version" ]; then
    echo "CHANGELOG.md says $version, but Cargo.toml says $built." >&2
    exit 1
fi
for file in changelog/*; do
    [ -e "$file" ] || continue
    echo "$version was prepared without $file, so this commit can't be published as $version. \"Releases\" in CONTRIBUTING.md says what to do." >&2
    exit 1
done
echo "$version"
