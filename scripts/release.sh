#!/usr/bin/env bash
# Opens the pull request of a release: it sets the version and moves the files in `changelog/`
# into CHANGELOG.md. Nothing is published, and somebody reads and merges it first. It takes the
# newest main into a folder of its own, so your own work stays as it is and stays out.
#
# It also has to run in the Bash 3.2 and with the sed and awk of macOS.
set -euo pipefail

fail() {
    printf '%s\n' "$@" >&2
    exit 1
}

usage="Say which version, such as: just release 0.2.0"
number='(0|[1-9][0-9]*)'
[[ ${1:-} =~ ^$number\.$number\.$number$ ]] || fail "$usage"
version=$1
shift
is_stable='' is_dry_run=''
for option in "$@"; do
    case $option in
    --stable) is_stable=yes ;;
    --dry-run) is_dry_run=yes ;;
    *) fail "$usage" ;;
    esac
done
IFS=. read -r major minor patch <<<"$version"
branch=chore/release-${version//./-}

repo=$(git rev-parse --show-toplevel)
cd "$repo"
[ "$(git rev-parse --is-shallow-repository)" = false ] ||
    fail "This clone lacks older commits. Get them with: git fetch --unshallow"
git fetch --quiet --tags origin +refs/heads/main:refs/remotes/origin/main
[ -z "$(git ls-remote origin "refs/heads/$branch")" ] ||
    fail "The branch $branch is there already. Use its pull request, or delete the branch."

prepared=$(git show origin/main:CHANGELOG.md | sed -n 's/^## \([0-9][0-9.]*\) - .*/\1/p' | sed -n 1p)
[ -z "$prepared" ] || [ -n "$(git tag --list "v$prepared")" ] ||
    fail "Version $prepared isn't published yet, so publish it first. To give it up, take its heading out of CHANGELOG.md."
last=$(git tag --list 'v[0-9]*' --sort=-version:refname | grep -E '^v[0-9.]+$' | sed -n 1p || true)
last=${last#v}
IFS=. read -r last_major last_minor last_patch <<<"${last:-0.0.0}"
if [ "$major" -gt 0 ] && [ "$last_major" -eq 0 ] && [ -z "$is_stable" ]; then
    fail "cruisectl stays below 1.0 until it is ready. If it is: just release $version --stable"
fi
missing=''
if [ -n "$last" ]; then
    ((major > last_major || major == last_major && (minor > last_minor ||
        minor == last_minor && patch > last_patch))) ||
        fail "$version isn't newer than $last, the last release."
    # Below 1.0, the second number says that something breaks, and from then on the first.
    next=0.$((last_minor + 1)).0
    same=$((major == last_major && minor == last_minor))
    if [ "$last_major" -gt 0 ]; then
        next=$((last_major + 1)).0.0
        same=$((major == last_major))
    fi
    breaking=$(git log --format=%s "v$last..origin/main" | grep -E '^[a-z]+(\([^)]*\))?!:' || true)
    [ "$same" = 0 ] || [ -z "$breaking" ] ||
        fail "These changes since $last break something, so use: just release $next" "$breaking"

    # Somebody may have forgotten these. Each commit on main is one pull request.
    while read -r commit title; do
        [[ $title =~ ^((feat|fix|perf)(\([^\)]*\))?|[a-z]+(\([^\)]*\))?!): ]] || continue
        [ -n "$(git show --format= --name-only "$commit" -- changelog CHANGELOG.md)" ] ||
            missing+="- $title"$'\n'
    done < <(git log --reverse --format='%H %s' "v$last..origin/main")
fi

folder=$(mktemp -d)
clean_up() {
    cd "$repo"
    git worktree remove --force "$folder/main" 2>/dev/null || true
    rm -rf "$folder"
}
trap clean_up EXIT
git worktree add --quiet --detach "$folder/main" origin/main
cd "$folder/main"

before=$(sed -n '/^\[workspace\.package\]$/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)
[ -n "$before" ] || fail "Cargo.toml has no version below [workspace.package]."
if [ "$before" != "$version" ]; then
    for file in Cargo.toml crates/*/Cargo.toml; do
        sed -e "/^\[workspace\.package\]$/,/^\[/s/^version = .*/version = \"$version\"/" \
            -e "s/^\(cruisectl-.* = { version = \)\"[^\"]*\"/\1\"$version\"/" \
            "$file" >"$folder/manifest"
        cat "$folder/manifest" >"$file"
    done
    cargo update --quiet --workspace
fi

for file in changelog/*; do
    [ -e "$file" ] || continue
    [[ $file =~ ^changelog/[a-z0-9-]+\.(added|changed|removed|fixed|security)\.md$ ]] ||
        fail "$file needs a name such as changelog/filter-runs.added.md"
    kind=${BASH_REMATCH[1]}
    text=$(cat "$file")
    [[ $text = [!\ -]* && $text != *$'\n'* ]] ||
        fail "$file has to be one line of text, without a dash in front."
    printf '%s %s\n' "$kind" "$text"
done >"$folder/new"

awk -v title="## $version - $(date -u +%Y-%m-%d)" '
    function stop(why) { print why >"/dev/stderr"; stopped = 1; exit 1 }
    function write_release(    at, all, found) {
        print "## Unreleased\n\n" title
        for (at = 1; at <= count; at++) {
            all = lines[kinds[at]] added[kinds[at]]
            if (!all) continue
            printf "\n### %s\n\n%s", kinds[at], all
            found = 1
        }
        if (!found) stop("There is nothing to release: no files in changelog/, and no lines below Unreleased.")
    }
    BEGIN {
        count = split("Added Changed Removed Fixed Security", kinds, " ")
        for (at = 1; at <= count; at++) heading[tolower(kinds[at])] = kinds[at]
    }
    part == "new" {
        kind = heading[$1]
        sub(/^[a-z]+ /, "")
        added[kind] = added[kind] "- " $0 "\n"
        next
    }
    $0 == "## Unreleased" { inside = was_there = 1; kind = ""; next }
    inside && /^## / {
        write_release()
        print ""
        inside = 0
    }
    !inside { print; next }
    /^### / {
        kind = heading[tolower(substr($0, 5))]
        if (!kind) stop("CHANGELOG.md has an unknown heading below Unreleased: " $0)
        next
    }
    /^$/ { next }
    !kind { stop("CHANGELOG.md has a line below Unreleased without a heading such as Added: " $0) }
    { lines[kind] = lines[kind] $0 "\n" }
    END {
        if (stopped) exit 1
        if (!was_there) stop("CHANGELOG.md has no heading \"## Unreleased\".")
        if (inside) write_release()
    }
' part=new "$folder/new" part=changelog CHANGELOG.md >"$folder/changelog"
cat "$folder/changelog" >CHANGELOG.md
rm -rf changelog

body="## Summary

Version $version. Read the changelog as somebody who uses cruisectl would, and correct it in this branch. The date is the day when this was opened.
"
[ -z "$missing" ] || body+="
These changes since $last have no line in the changelog:

$missing"
body+="
## Test plan

The checks of this pull request.

## Changelog

The files of \`changelog/\` moved to \`CHANGELOG.md\`."

git add --all
git commit --quiet --message "chore: release $version"
if [ -n "$is_dry_run" ]; then
    git --no-pager show --format= HEAD
    printf '\n%s\n' "$body"
    exit
fi
git push --quiet origin "HEAD:refs/heads/$branch"
gh pr create --base main --head "$branch" --title "chore: release $version" --body "$body" ||
    fail "The branch $branch is there, but not its pull request. Open it on GitHub, or delete the branch and start again."
