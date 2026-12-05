#!/usr/bin/env bash
# macOS release package of Strax: Strax.app with one universal program
# (Apple silicon and Intel) in a disk image.
#
# usage: packaging/macos/package.sh BINARY_X86_64 BINARY_AARCH64 COMMON OUT
#
#   BINARY_*  the release builds for both architectures
#   COMMON    folder with grammars/, extensions/ and THIRD-PARTY-LICENSES.html (the
#             "prepare" job of .github/workflows/release.yml)
#   OUT       folder the disk image is written to
#
# VERSION and BIN (the program name from crates/strax-app/Cargo.toml) come
# from the environment. Run it from the repository root. With
# MACOS_SIGNING_IDENTITY (import-certificate.sh) the app is signed with
# that Developer ID, and with APPLE_ID, APPLE_TEAM_ID and APPLE_APP_PASSWORD
# also notarized; otherwise it gets an ad hoc signature.
#
# The bundle; the program finds its grammars and extensions in
# ../Resources (crates/strax-app/src/paths.rs):
#
#   Strax.app/Contents/Info.plist
#   Strax.app/Contents/MacOS/strax
#   Strax.app/Contents/Resources/strax.icns
#   Strax.app/Contents/Resources/grammars/
#   Strax.app/Contents/Resources/extensions/
#   Strax.app/Contents/Resources/LICENSE, THIRD-PARTY-LICENSES.html

set -euo pipefail

intel=$1 arm=$2 common=$3 out=$4
: "${VERSION:?}" "${BIN:?}"
identity=${MACOS_SIGNING_IDENTITY:-}

here=packaging/macos
name="$BIN-$VERSION-macos-universal"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"
stage="$work/stage"
app="$stage/Strax.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

lipo -create -output "$app/Contents/MacOS/$BIN" "$intel" "$arm"
lipo -info "$app/Contents/MacOS/$BIN"
# CFBundleVersion takes numbers and dots only: 0.2.0-rc.1 becomes 0.2.0.
sed -e "s/@BIN@/$BIN/g" -e "s/@VERSION@/$VERSION/g" -e "s/@BUNDLE_VERSION@/${VERSION%%-*}/g" \
    "$here/Info.plist" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
cp "assets/icon/$BIN.icns" "$app/Contents/Resources/"
for resource in grammars extensions; do
    cp -R "$common/$resource" "$app/Contents/Resources/$resource"
    find "$app/Contents/Resources/$resource" -type f -exec chmod 644 {} +
done
cp LICENSE "$common/THIRD-PARTY-LICENSES.html" "$app/Contents/Resources/"

if [ -n "$identity" ]; then
    codesign --force --timestamp --options runtime \
        --entitlements "$here/entitlements.plist" --sign "$identity" "$app"
else
    # Apple silicon runs no unsigned code, and a downloaded bundle whose
    # files no signature covers counts as damaged. Ad hoc covers both.
    codesign --force --sign - "$app"
fi
codesign --verify --strict --verbose=2 "$app"

ln -s /Applications "$stage/Applications"
dmg="$out/$name.dmg"
# hdiutil fails now and then with "Resource busy" on CI machines.
for attempt in 1 2 3; do
    if hdiutil create -volname "Strax $VERSION" -srcfolder "$stage" -fs HFS+ -format ULMO -ov "$dmg"; then
        break
    fi
    if [ "$attempt" = 3 ]; then
        exit 1
    fi
    sleep 10
done

if [ -n "$identity" ]; then
    codesign --force --timestamp --sign "$identity" "$dmg"
    if [ -n "${APPLE_ID:-}" ] && [ -n "${APPLE_TEAM_ID:-}" ] && [ -n "${APPLE_APP_PASSWORD:-}" ]; then
        credentials=(--apple-id "$APPLE_ID" --team-id "$APPLE_TEAM_ID" --password "$APPLE_APP_PASSWORD")
        result=$(xcrun notarytool submit "$dmg" "${credentials[@]}" --wait --output-format json)
        echo "$result"
        if [ "$(jq -r .status <<< "$result")" != Accepted ]; then
            xcrun notarytool log "$(jq -r .id <<< "$result")" "${credentials[@]}"
            exit 1
        fi
        xcrun stapler staple "$dmg"
    else
        echo "::warning::Signed but not notarized: APPLE_ID, APPLE_TEAM_ID or APPLE_APP_PASSWORD is missing"
    fi
fi

ls -l "$out"
