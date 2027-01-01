#!/usr/bin/env bash
# A made-up certificate and a made-up answer of Apple. Everything else is real.
set -euo pipefail
work=$(mktemp -d)
openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj "/CN=Developer ID Application: Rehearsal" \
    -addext "extendedKeyUsage=critical,codeSigning" -addext "keyUsage=critical,digitalSignature" \
    -keyout "$work/key.pem" -out "$work/cert.pem" 2>/dev/null
/opt/homebrew/opt/openssl@3/bin/openssl pkcs12 -export -legacy -inkey "$work/key.pem" -in "$work/cert.pem" -passout pass:rehearsal -out "$work/cert.p12"
mkdir "$work/bin"
cat > "$work/bin/xcrun" <<'X'
#!/usr/bin/env bash
[ "$1 $2" = "notarytool submit" ] && [ -s "$3" ] && grep -q rehearsal "$5" || exit 3
printf '{"id":"00000000-0000-0000-0000-000000000000","message":"Processing complete","status":"%s"}\n' "${ANSWER:-Accepted}"
X
cat > "$work/bin/codesign" <<'X'
#!/usr/bin/env bash
case " $* " in *" --check-notarization "*) exit 0 ;; esac
exec /usr/bin/codesign "$@"
X
chmod +x "$work/bin/"*
export APPLE_CERTIFICATE=$(base64 <"$work/cert.p12") APPLE_CERTIFICATE_PASSWORD=rehearsal APPLE_KEY=rehearsal APPLE_KEY_ID=a APPLE_KEY_ISSUER=b
before=$(security list-keychains)
PATH=$work/bin:$PATH scripts/sign.sh files
[ "$before" = "$(security list-keychains)" ]
tar -xzf files/cruisectl-aarch64-apple-darwin.tar.gz -C "$work"
/usr/bin/codesign --display --verbose=4 "$work"/cruisectl-*/cruisectl; tar -tvzf files/cruisectl-aarch64-apple-darwin.tar.gz
