#!/usr/bin/env bash
# Windows release packages of Strax: a portable ZIP and an MSI installer.
#
# usage: packaging/windows/package.sh BINARY ARCH COMMON OUT
#
#   BINARY  the release build of the program (strax.exe)
#   ARCH    x86_64 or aarch64
#   COMMON  folder with grammars/, extensions/ and THIRD-PARTY-LICENSES.html (the
#           "prepare" job of .github/workflows/release.yml)
#   OUT     folder the packages are written to
#
# VERSION and BIN (the program name from crates/strax-app/Cargo.toml) come
# from the environment. Runs in Git Bash from the repository root, with
# 7-Zip and the WiX Toolset 5 (`wix` with WixToolset.UI.wixext) on the PATH.
#
# Both packages hold the same folder; the program finds its grammars and
# extensions beside itself (crates/strax-app/src/paths.rs):
#
#   strax.exe
#   grammars\
#   extensions\
#   LICENSE.txt
#   THIRD-PARTY-LICENSES.html

set -euo pipefail

binary=$1 arch=$2 common=$3 out=$4
: "${VERSION:?}" "${BIN:?}"

case $arch in
    x86_64) msi_arch=x64 ;;
    aarch64) msi_arch=arm64 ;;
    *)
        echo "unknown architecture: $arch" >&2
        exit 2
        ;;
esac

name="$BIN-$VERSION-windows-$arch"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"

# Portable ZIP.
root="$work/$name"
mkdir -p "$root"
cp "$binary" "$root/$BIN.exe"
cp -R "$common/grammars" "$root/grammars"
cp -R "$common/extensions" "$root/extensions"
cp LICENSE "$root/LICENSE.txt"
cp "$common/THIRD-PARTY-LICENSES.html" "$root/"
(cd "$work" && 7z a -tzip -mx=9 -bd "$name.zip" "$name" > /dev/null)
mv "$work/$name.zip" "$out/"

# MSI. The licence page of the installer wants RTF.
rtf="$work/license.rtf"
{
    printf '{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0\\fswiss Segoe UI;}}\\f0\\fs18\n'
    sed -e 's/\\/\\\\/g' -e 's/{/\\{/g' -e 's/}/\\}/g' -e 's/$/\\par/' LICENSE
    printf '}\n'
} > "$rtf"
# WiX is a Windows program: it gets Windows paths.
windows_path() { cygpath --windows --absolute "$1"; }
msi="$work/$name.msi"
wix build packaging/windows/strax.wxs \
    -arch "$msi_arch" \
    -ext WixToolset.UI.wixext \
    -d Version="${VERSION%%-*}" \
    -d Bin="$BIN" \
    -d StageDir="$(windows_path "$root")" \
    -d IconFile="$(windows_path "assets/icon/$BIN.ico")" \
    -d LicenseRtf="$(windows_path "$rtf")" \
    -o "$(windows_path "$msi")"
# The ICE checks of Windows Installer.
wix msi validate "$(windows_path "$msi")"
mv "$msi" "$out/"

ls -l "$out"
