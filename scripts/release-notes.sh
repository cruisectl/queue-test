#!/usr/bin/env bash
# Prints the part of CHANGELOG.md about one version, for the page of its release. There,
# a link to a file of the repository needs the whole address.
set -euo pipefail

version=${1:-}
files=https://github.com/cruisectl/queue-test/blob/v$version
notes=$(awk -v start="## $version - " '
    /^## / { inside = index($0, start) == 1; next }
    inside
' CHANGELOG.md | sed -e '/./,$!d')
[ -n "$version" ] && [ -n "$notes" ] || { echo "CHANGELOG.md says nothing about version ${version:-?}." >&2; exit 1; }

# A link in backticks is an example, so only what stands outside of them changes.
awk -v files="$files" -F '`' -v OFS='`' '{
    for (at = 1; at <= NF; at += 2) {
        gsub(/\]\(#/, "](" files "/CHANGELOG.md#", $at)
        gsub(/\]\(/, "](" files "/", $at)
        gsub("\\]\\(" files "/https://", "](https://", $at)
        gsub("\\]\\(" files "/" files, "](" files, $at)
    }
    print
}' <<<"$notes"
