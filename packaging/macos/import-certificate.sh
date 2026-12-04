#!/usr/bin/env bash
# Imports the Developer ID certificate for signing Strax.app into a keychain
# of its own and names the signing identity in MACOS_SIGNING_IDENTITY for
# the following steps of the workflow. Without MACOS_CERTIFICATE it does
# nothing, and package.sh signs the app ad hoc (docs/RELEASE.md).
#
#   MACOS_CERTIFICATE           certificate with private key, .p12 in Base64
#   MACOS_CERTIFICATE_PASSWORD  its password

set -euo pipefail

if [ -z "${MACOS_CERTIFICATE:-}" ]; then
    echo "No MACOS_CERTIFICATE: the app is signed ad hoc and not notarized."
    exit 0
fi

keychain="$RUNNER_TEMP/signing.keychain-db"
password=$(openssl rand -base64 24)
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 21600 "$keychain"
security unlock-keychain -p "$password" "$keychain"

certificate="$RUNNER_TEMP/certificate.p12"
base64 --decode <<< "$MACOS_CERTIFICATE" > "$certificate"
security import "$certificate" -k "$keychain" -P "$MACOS_CERTIFICATE_PASSWORD" -T /usr/bin/codesign
rm -f "$certificate"
# Lets codesign use the key without asking.
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$password" "$keychain" > /dev/null
# Searched by codesign, next to the keychains already there.
read -r -a keychains <<< "$(security list-keychains -d user | tr -d '"')"
security list-keychains -d user -s "$keychain" "${keychains[@]}"

identity=$(security find-identity -v -p codesigning "$keychain" |
    awk -F'"' '/Developer ID Application/ { print $2; exit }')
if [ -z "$identity" ]; then
    echo "The certificate holds no \"Developer ID Application\" identity" >&2
    exit 1
fi
echo "MACOS_SIGNING_IDENTITY=$identity" >> "$GITHUB_ENV"
echo "Signing as $identity"
