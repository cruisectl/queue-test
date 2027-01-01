#!/usr/bin/env bash
# Installs cruisectl from the recipe in this folder, as somebody new would, and removes it again.
# Meant for the fresh systems of GitHub: it replaces the tap that Homebrew has.
set -euo pipefail
cd "$(dirname "$0")/.."

# An update would put the published recipe back while this one is tried.
export HOMEBREW_NO_AUTO_UPDATE=1
name=cruisectl/tap/cruisectl
tap=$(brew --repository)/Library/Taps/cruisectl/homebrew-tap
rm -rf "$tap"
mkdir -p "$(dirname "$tap")"
cp -R . "$tap"

brew install "$name"
brew style "$name"
brew audit --strict --online "$name"
brew test "$name"

# Homebrew may change programs while it installs them. Then the signature for macOS would be gone.
program=$(brew --prefix "$name")/bin/cruisectl
original=$(mktemp -d)
tar -xzf "$(brew --cache "$name")" -C "$original"
cmp "$program" "$original"/*/cruisectl
if [ "$(uname)" = Darwin ]; then
    codesign --verify --strict --check-notarization -R=notarized "$program"
fi
"$program" --version

brew uninstall "$name"
