#!/usr/bin/env bash
# Publishes an AUR package of Strax for a released version: takes the
# PKGBUILD from packaging/aur/PACKAGE, sets pkgver, pkgrel and the
# checksums, builds the package as a test, writes .SRCINFO and pushes both
# to the AUR. A package the AUR does not have yet is created by the push.
# .github/workflows/publish.yml runs it in an Arch Linux container after
# each release; the setup is in docs/RELEASE.md.
#
# usage: packaging/aur/publish.sh PACKAGE VERSION [--dry-run]
#
#   PACKAGE    strax or strax-bin
#   VERSION    the released version without "v", e.g. 0.1.0
#   --dry-run  everything except the push
#
#   AUR_SSH_PRIVATE_KEY  private key of the AUR account (not for --dry-run)
#   AUR_USERNAME         author of the AUR commit (optional; the same
#   AUR_EMAIL            secrets as in the AUR workflow of mdnotes)
#
# Started as root (in the container), it installs the tools, creates a
# build user and runs itself again as that user: makepkg refuses root.

set -euo pipefail

# The AUR's SSH host key; fingerprint SHA256:RFzBCUItH9LZS0cKB5UE6ceAYhBD5C8GeOBip8Z11+4
# as published on https://aur.archlinux.org.
aur_host_key='aur.archlinux.org ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIEuBKrPzbawxA/k2g6NcyV5jmqwJ2s+zpgZGZ7tpLIcN'

if [ "$(id -u)" = 0 ]; then
    pacman -Syu --noconfirm --needed base-devel git namcap openssh pacman-contrib sudo
    id builder > /dev/null 2>&1 || useradd --create-home builder
    echo 'builder ALL=(ALL) NOPASSWD: /usr/bin/pacman' > /etc/sudoers.d/builder
    exec sudo --user=builder \
        --preserve-env=AUR_SSH_PRIVATE_KEY,AUR_USERNAME,AUR_EMAIL \
        "$0" "$@"
fi

package=${1:?usage: publish.sh PACKAGE VERSION [--dry-run]}
version=${2:?usage: publish.sh PACKAGE VERSION [--dry-run]}
dry_run=false
[ "${3:-}" = --dry-run ] && dry_run=true

here=$(cd "$(dirname "$0")" && pwd)
if [ ! -f "$here/$package/PKGBUILD" ]; then
    echo "no PKGBUILD in $here/$package" >&2
    exit 2
fi
# pkgver allows no hyphen; pre-releases are not published to the AUR.
if ! [[ "$version" =~ ^[0-9]+(\.[0-9]+)*$ ]]; then
    echo "not a release version: $version" >&2
    exit 2
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# Runs a command up to four times, with growing pauses in between. The AUR
# drops connections now and then: the push of strax-bin 0.4.0 failed with
# "Connection closed by ... port 22" while strax went through ten minutes
# later with the same key.
retry() {
    local attempt
    for attempt in 1 2 3; do
        "$@" && return 0
        echo "Attempt $attempt failed; trying again in $((attempt * 30)) s." >&2
        sleep $((attempt * 30))
    done
    "$@"
}

# The package as the AUR has it; an empty repository for a new package.
clone_aur() {
    rm -rf "$work/aur"
    git clone --quiet "https://aur.archlinux.org/$package.git" "$work/aur"
}
retry clone_aur
aur_version='' aur_release=0
if [ -f "$work/aur/.SRCINFO" ]; then
    aur_version=$(sed -n 's/^\tpkgver = //p' "$work/aur/.SRCINFO")
    aur_release=$(sed -n 's/^\tpkgrel = //p' "$work/aur/.SRCINFO")
fi

set_field() { sed -i "s/^$1=.*/$1=$2/" PKGBUILD; }

mkdir "$work/build"
cp "$here/$package/PKGBUILD" "$work/build/"
cd "$work/build"
set_field pkgver "$version"
set_field pkgrel 1
if [ "$aur_version" = "$version" ]; then
    set_field pkgrel "$aur_release"
fi
updpkgsums
# A changed PKGBUILD for the version the AUR already has gets a new pkgrel.
if [ "$aur_version" = "$version" ] && ! cmp -s PKGBUILD "$work/aur/PKGBUILD"; then
    set_field pkgrel $((aur_release + 1))
fi

makepkg --syncdeps --noconfirm --cleanbuild
makepkg --printsrcinfo > .SRCINFO
namcap PKGBUILD ./*.pkg.tar.*

if cmp -s PKGBUILD "$work/aur/PKGBUILD"; then
    echo "The AUR already has this PKGBUILD of $package; nothing to push."
    exit 0
fi

cp PKGBUILD .SRCINFO "$work/aur/"
cd "$work/aur"
git add PKGBUILD .SRCINFO
release=$(sed -n 's/^pkgrel=//p' PKGBUILD)
git -c user.name="${AUR_USERNAME:-github-actions[bot]}" \
    -c user.email="${AUR_EMAIL:-41898282+github-actions[bot]@users.noreply.github.com}" \
    commit --quiet --message "Update to $version-$release"
git show --stat HEAD

if $dry_run; then
    echo "Dry run: not pushed."
    exit 0
fi

: "${AUR_SSH_PRIVATE_KEY:?the secret AUR_SSH_PRIVATE_KEY is not set}"
mkdir -m 700 "$work/ssh"
printf '%s\n' "$AUR_SSH_PRIVATE_KEY" > "$work/ssh/key"
chmod 600 "$work/ssh/key"
echo "$aur_host_key" > "$work/ssh/known_hosts"
export GIT_SSH_COMMAND="ssh -i $work/ssh/key -o IdentitiesOnly=yes -o UserKnownHostsFile=$work/ssh/known_hosts -o StrictHostKeyChecking=yes"
retry git push "ssh://aur@aur.archlinux.org/$package.git" HEAD:master
echo "Published $package $version-$release to the AUR."
