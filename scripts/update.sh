#!/usr/bin/env bash
# Writes the newest release of cruisectl into the recipe, or the version that you name.
# It changes nothing if the recipe already has it.
set -euo pipefail
cd "$(dirname "$0")/.."

repo=cruisectl/queue-test
recipe=Formula/cruisectl.rb
tag=${1:-$(gh api "repos/$repo/releases/latest" --jq .tag_name)}
if [[ ! $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "This isn't a version such as v0.1.0: $tag" >&2
    exit 1
fi

files=$(mktemp -d)
trap 'rm -rf "$files"' EXIT
new=$files/recipe
sed "s|releases/download/v[^/]*/|releases/download/$tag/|" "$recipe" >"$new"
if cmp -s "$recipe" "$new"; then
    echo "The recipe already has $tag."
    exit
fi

for target in aarch64-apple-darwin aarch64-unknown-linux-gnu x86_64-unknown-linux-gnu; do
    name=cruisectl-$target.tar.gz
    gh release download "$tag" --repo "$repo" --pattern "$name" --dir "$files"
    # A file that the release workflow on main didn't build never gets into the recipe.
    gh attestation verify "$files/$name" --repo "$repo" \
        --signer-workflow "$repo/.github/workflows/release.yml" --source-ref refs/heads/test/release-rehearsal
    sum=$(sha256sum "$files/$name" | cut -d ' ' -f 1)
    # The checksum is in the line after the address.
    sed "\|/$name\"|{n;s|sha256 \"[0-9a-f]*\"|sha256 \"$sum\"|;}" "$new" >"$new.next"
    grep -q "sha256 \"$sum\"" "$new.next"
    mv "$new.next" "$new"
done
cp "$new" "$recipe"
echo "The recipe has $tag now."
