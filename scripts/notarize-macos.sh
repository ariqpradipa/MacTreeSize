#!/usr/bin/env bash
set -euo pipefail

: "${MACOS_CERTIFICATE_BASE64:?Missing Developer ID Application certificate}"
: "${MACOS_CERTIFICATE_PASSWORD:?Missing PKCS#12 password}"
: "${APPLE_API_KEY_BASE64:?Missing App Store Connect team API key}"
: "${APPLE_API_KEY_ID:?Missing key ID}"
: "${APPLE_API_ISSUER_ID:?Missing issuer ID}"

cd "$(dirname "${BASH_SOURCE[0]}")/.."
app=dist/MacTreeSize.app
umask 077
work=$(mktemp -d)
keychain="$work/signing.keychain-db"
cleanup() {
    security delete-keychain "$keychain" >/dev/null 2>&1 || true
    rm -rf "$work"
}
trap cleanup EXIT

printf '%s' "$MACOS_CERTIFICATE_BASE64" | base64 --decode > "$work/signing.p12"
printf '%s' "$APPLE_API_KEY_BASE64" | base64 --decode > "$work/key.p8"
unset MACOS_CERTIFICATE_BASE64 APPLE_API_KEY_BASE64
password=$(openssl rand -hex 32)
security create-keychain -p "$password" "$keychain"
security unlock-keychain -p "$password" "$keychain"
security import "$work/signing.p12" -k "$keychain" -P "$MACOS_CERTIFICATE_PASSWORD" -T /usr/bin/codesign
unset MACOS_CERTIFICATE_PASSWORD
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$password" "$keychain" >/dev/null
identity=$(security find-identity -v -p codesigning "$keychain" | awk '/"Developer ID Application:/ {print $2}')
if [[ ! "$identity" =~ ^[0-9A-Fa-f]{40}$ ]]; then
    echo "Expected one valid Developer ID Application identity in the certificate." >&2
    exit 1
fi

codesign --force --options runtime --timestamp --keychain "$keychain" --sign "$identity" "$app"
codesign --verify --strict --all-architectures "$app"
ditto -c -k --keepParent "$app" "$work/submission.zip"
xcrun notarytool submit "$work/submission.zip" \
    --key "$work/key.p8" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID" \
    --wait --timeout 30m --output-format json > "$work/result.json"
cat "$work/result.json"
[[ "$(plutil -extract status raw -o - "$work/result.json")" == Accepted ]]
xcrun stapler staple "$app"
xcrun stapler validate "$app"
spctl --assess --type execute --verbose "$app"
