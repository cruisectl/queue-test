#!/bin/sh
# Installs cruisectl, or updates it:
#
#     curl -fsSL https://github.com/cruisectl/queue-test/releases/latest/download/install.sh | sh
#
# It loads the program for this system, compares it with the checksums of the release and puts
# it into ~/.local/bin. Nothing else on your computer changes. You can set these before `sh`:
#
#     CRUISECTL_VERSION=0.1.0       another version than the newest
#     CRUISECTL_FOLDER=/some/where  another folder than ~/.local/bin
#     CRUISECTL_RELEASE=https://…   another place with the files of a release, to try one
set -eu

repo=https://github.com/cruisectl/queue-test
build="cargo install --locked --git $repo"

fail() {
    printf '%s\n' "$@" >&2
    exit 1
}

get() {
    curl --proto-redir '=https' --fail --silent --show-error --location "$release/$1" --output "$work/$1" ||
        fail "The download of $release/$1 failed. Nothing was changed."
}

checksum() {
    if command -v sha256sum >/dev/null; then
        sha256sum "$1"
    else
        shasum -a 256 "$1"
    fi | cut -d ' ' -f 1
}

# All of it is in a function, so that a script that was cut off on its way does nothing.
main() {
    computer="$(uname -s) $(uname -m)"
    case $computer in
    "Linux x86_64") target=x86_64-unknown-linux-gnu ;;
    "Linux aarch64" | "Linux arm64") target=aarch64-unknown-linux-gnu ;;
    "Darwin arm64") target=aarch64-apple-darwin ;;
    *) fail "There is no ready program for $computer. With Rust, you can build it: $build" ;;
    esac
    release=$repo/releases/latest/download
    [ -z "${CRUISECTL_VERSION:-}" ] || release=$repo/releases/download/v$CRUISECTL_VERSION
    release=${CRUISECTL_RELEASE:-$release}
    folder=${CRUISECTL_FOLDER:-$HOME/.local/bin}
    name=cruisectl-$target

    work=$(mktemp -d)
    new=$work/new
    trap 'rm -rf "$work" "$new"' EXIT
    trap 'exit 1' HUP INT TERM
    get "$name.tar.gz"
    get SHA256SUMS
    wanted=$(sed -n "s/^\([0-9a-f]*\)  $name\.tar\.gz\$/\1/p" "$work/SHA256SUMS")
    [ -n "$wanted" ] && [ "$(checksum "$work/$name.tar.gz")" = "$wanted" ] ||
        fail "The download doesn't fit its checksum, so it wasn't installed. Try it again later."
    tar -xzf "$work/$name.tar.gz" -C "$work"
    version=$("$work/$name/cruisectl" --version) ||
        fail "The ready program doesn't start on this system, so it wasn't installed." \
            "On Linux, it needs the glibc of Debian 12 or newer. With Rust, you can build it: $build"

    mkdir -p "$folder"
    is_update=no
    [ ! -e "$folder/cruisectl" ] || is_update=yes
    # A program that runs can't be written to, but another one can take its name.
    new=$folder/.cruisectl-$$
    cp "$work/$name/cruisectl" "$new"
    mv -f "$new" "$folder/cruisectl"

    echo "$version is installed: $folder/cruisectl"
    if [ "$is_update" = yes ]; then
        echo "If the version before still runs, stop it: cruisectl stop"
    else
        echo "To try it with made-up data, run: cruisectl --demo"
    fi
    found=$(command -v cruisectl || true)
    if [ -z "$found" ]; then
        echo
        echo "Your shell doesn't look into this folder yet. Add this line to the file that your shell"
        echo "reads at its start, such as ~/.bashrc or ~/.zshrc, and open a new terminal:"
        echo
        echo "    export PATH=\"$folder:\$PATH\""
    elif [ "$found" != "$folder/cruisectl" ]; then
        echo
        echo "Your shell starts another cruisectl: $found"
        echo "Remove that one. If you installed it with Cargo, run: cargo uninstall cruisectl"
    fi
}

main
