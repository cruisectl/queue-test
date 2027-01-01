#!/usr/bin/env bash
# Signs the Mac version in a folder of release files, lets Apple check it, and packs it again.
# macOS only starts a downloaded program without a warning if Apple has checked it.
#
#     scripts/sign.sh target/release-files
#
# It needs a Mac and these variables:
#
#     APPLE_CERTIFICATE            the certificate "Developer ID Application" with its key,
#                                  as a .p12 file in base64
#     APPLE_CERTIFICATE_PASSWORD   the password of that file
#     APPLE_KEY                    the .p8 file of a key for App Store Connect
#     APPLE_KEY_ID                 the ID of that key
#     APPLE_KEY_ISSUER             the issuer ID that stands above the list of keys
set -euo pipefail

for name in APPLE_CERTIFICATE APPLE_CERTIFICATE_PASSWORD APPLE_KEY APPLE_KEY_ID APPLE_KEY_ISSUER; do
    [ -n "${!name:-}" ] || { echo "$name is missing." >&2; exit 1; }
done
cd "$1"
name=cruisectl-aarch64-apple-darwin

# The archive comes from a job that ran the code of all libraries. A link in it could make this
# script write a secret into what is published, so only the usual files may be in there, and
# they get a folder of their own.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/program" "$work/secret"
chmod 700 "$work/secret"
unexpected=$(
    tar -tzf "$name.tar.gz" | grep -vxE "$name/|$name/(cruisectl|LICENSE|THIRD-PARTY-LICENSES.txt)" || true
    tar -tvzf "$name.tar.gz" | grep -v '^[-d]' || true
)
if [ -n "$unexpected" ]; then
    printf '%s\n' "$name.tar.gz has something unexpected:" "$unexpected" >&2
    exit 1
fi
tar -xpzf "$name.tar.gz" -C "$work/program"
program=$work/program/$name/cruisectl

keychain=$work/secret/release.keychain-db
trap 'security delete-keychain "$keychain" >/dev/null 2>&1 || true; rm -rf "$work"' EXIT

# A keychain only for this, so no other one is opened or changed.
password=$(openssl rand -hex 32)
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -t 3600 "$keychain"
security unlock-keychain -p "$password" "$keychain"
printf %s "$APPLE_CERTIFICATE" | base64 --decode >"$work/secret/certificate.p12"
security import "$work/secret/certificate.p12" -k "$keychain" -f pkcs12 -P "$APPLE_CERTIFICATE_PASSWORD" -T /usr/bin/codesign >/dev/null
rm "$work/secret/certificate.p12"
# Without this, macOS asks in a window whether codesign may use the key.
security set-key-partition-list -S apple-tool:,apple: -k "$password" "$keychain" >/dev/null
identity=$(security find-identity -p codesigning "$keychain" | sed -n 's/^ *[0-9]*) \([0-9A-F]\{40\}\) .*/\1/p' | sort -u)
if [ "${#identity}" -ne 40 ]; then
    echo "The .p12 file has to hold exactly one certificate with its key." >&2
    exit 1
fi

# Never change the identifier: the keychain of a user knows by it who may read the tokens.
codesign --sign "$identity" --keychain "$keychain" --identifier dev.cruisectl.cruisectl \
    --options runtime --timestamp --force "$program"
codesign --verify --strict --verbose=2 "$program"

printf '%s\n' "$APPLE_KEY" >"$work/secret/key.p8"
ditto -c -k "$program" "$work/program.zip"
apple() {
    xcrun notarytool "$1" "$2" --key "$work/secret/key.p8" --key-id "$APPLE_KEY_ID" --issuer "$APPLE_KEY_ISSUER" "${@:3}"
}
# It also ends well when Apple refuses the program, so only the answer counts.
answer=$(apple submit "$work/program.zip" --wait --timeout 1h --output-format json)
field() { sed -n "s/.*\"$1\" *: *\"\([^\"]*\)\".*/\1/p" <<<"$answer"; }
if [ "$(field status)" != Accepted ]; then
    echo "Apple didn't accept the program: $answer" >&2
    [ -z "$(field id)" ] || apple log "$(field id)" >&2
    exit 1
fi
codesign --verify --strict -R=notarized --check-notarization "$program"

# Without the variable, tar on a Mac adds files that only a Mac understands.
COPYFILE_DISABLE=1 tar -czf "$work/$name.tar.gz" -C "$work/program" "$name"
mv "$work/$name.tar.gz" "$name.tar.gz"
sum() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi; }
{ grep -v "  $name.tar.gz\$" SHA256SUMS || true; sum "$name.tar.gz"; } >"$work/sums"
mv "$work/sums" SHA256SUMS
chmod 644 SHA256SUMS "$name.tar.gz"
echo "Signed and checked by Apple: $name.tar.gz"
