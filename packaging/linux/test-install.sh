#!/usr/bin/env bash
# Installs the deb or rpm on a fresh system, starts the program and removes
# the package again. Runs as root inside a container of the distribution
# (.github/workflows/release.yml), never on a computer in use.
#
# usage: packaging/linux/test-install.sh FOLDER VERSION
#
#   FOLDER   holds the packages of this architecture
#   VERSION  the version the program must report

set -euo pipefail

folder=$(cd "$1" && pwd) version=$2
export DEBIAN_FRONTEND=noninteractive

if command -v apt-get > /dev/null; then
    format=deb
    apt-get update -qq
    apt-get install -y -qq --no-install-recommends "$folder"/strax_*.deb > /dev/null
    remove=(apt-get purge -y -qq strax)
elif command -v dnf > /dev/null; then
    format=rpm
    # The repository signs the packages, those of the release are unsigned.
    dnf install -y -q --nogpgcheck --setopt=install_weak_deps=False "$folder"/strax-*.rpm
    remove=(dnf remove -y -q strax)
else
    format=rpm
    zypper --non-interactive --quiet install --no-recommends --allow-unsigned-rpm "$folder"/strax-*.rpm
    remove=(zypper --non-interactive --quiet remove strax)
fi

reported=$(strax --version)
if [ "$reported" != "strax $version" ]; then
    echo "strax --version says '$reported', expected 'strax $version'" >&2
    exit 1
fi
[ "$(cat /usr/share/strax/package-format)" = "$format" ]
test -f /usr/share/strax/grammars/rust/grammar.wasm
test -f /usr/share/applications/strax.desktop
test -f /usr/share/icons/hicolor/256x256/apps/strax.png

# Loaded at run time, so a missing one shows only when a window opens.
ldconfig
for library in libwayland-client.so.0 libX11.so.6 libX11-xcb.so.1 libXcursor.so.1 \
    libXi.so.6 libxkbcommon.so.0 libxkbcommon-x11.so.0 libdbus-1.so.3; do
    if ! ldconfig -p | grep -qF "$library "; then
        echo "$library is missing after the installation" >&2
        exit 1
    fi
done

"${remove[@]}" > /dev/null
if [ -e /usr/bin/strax ] || [ -e /usr/share/strax ]; then
    echo "files are left after the removal" >&2
    exit 1
fi
. /etc/os-release
echo "$PRETTY_NAME: installed, started and removed strax $version"
