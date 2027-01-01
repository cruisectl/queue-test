#!/usr/bin/env bash
# Tries the files of a release before they are published, as somebody new would: it installs
# cruisectl, opens the demo and closes it. If a version is out already, it updates that one.
#
#     scripts/try-release.sh target/release-files               on this computer
#     scripts/try-release.sh target/release-files debian:12     on a fresh Linux, with Docker
#
# On this computer it uses a home of its own, so an installed cruisectl stays as it is.
set -euo pipefail

files=$(cd "$1" && pwd)
image=${2:-}
if [ -n "$image" ]; then
    here=$(cd "$(dirname "$0")" && pwd)
    # Some systems lack curl, or `script`, which plays the terminal below.
    exec docker run --rm --volume "$files:/files:ro" --volume "$here:/scripts:ro" \
        "$image" sh -euc '
            if ! command -v curl || ! command -v script; then
                if command -v apt-get; then apt-get update && apt-get install -y curl ca-certificates bsdutils
                else dnf install -y util-linux util-linux-script || dnf install -y util-linux
                fi
            fi >/dev/null
            useradd --create-home somebody
            su somebody -c "bash /scripts/try-release.sh /files"
        '
fi

home=$(mktemp -d)
trap 'HOME=$home "$home/.local/bin/cruisectl" stop --demo >/dev/null 2>&1 || true; rm -rf "$home"' EXIT
mkdir "$home/tmp"
export HOME=$home TMPDIR=$home/tmp TERM=xterm-256color PATH=$home/.local/bin:$PATH
unset XDG_RUNTIME_DIR XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_CACHE_HOME

# Opens the demo in a terminal of 160x45, types `:q` and expects a story of the demo.
open_demo() {
    demo='stty rows 45 cols 160; cruisectl --demo'
    { sleep 8; printf ':q\r'; sleep 4; } | if [ "$(uname)" = Darwin ]; then
        script -q "$home/screen" sh -c "$demo"
    else
        script --quiet --return --command "$demo" "$home/screen"
    fi >/dev/null
    grep -q PAY-155 "$home/screen" || { echo "The demo didn't show its stories:"; cat -v "$home/screen"; exit 1; } >&2
}

published=https://github.com/cruisectl/queue-test/releases/latest/download
answer=$(curl --proto-redir '=https' -sSL -w '%{http_code}' "$published/install.sh" -o "$home/published.sh")
if [ "$answer" != 404 ]; then
    # Anything else but the file is a problem of its own, and not the first release.
    [ "$answer" = 200 ] || { echo "GitHub answered $answer for the version that is out." >&2; exit 1; }
    echo "== The version that is out"
    sh "$home/published.sh"
    open_demo
fi
echo "== The new version"
CRUISECTL_RELEASE=file://$files sh "$files/install.sh"
cruisectl stop --demo
open_demo
cruisectl stop --demo
echo "== It works on $(uname -sm)${BASH_VERSION:+, $(sed -n 's/^PRETTY_NAME=//p' /etc/os-release 2>/dev/null || sw_vers -productVersion)}"
