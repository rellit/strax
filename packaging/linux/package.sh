#!/usr/bin/env bash
# Linux release packages of Strax: a portable tarball, an AppImage and
# packages for apt (deb) and dnf or zypper (rpm).
#
# usage: packaging/linux/package.sh BINARY ARCH COMMON OUT
#
#   BINARY  the release build of the program
#   ARCH    x86_64 or aarch64
#   COMMON  folder with grammars/, extensions/ and THIRD-PARTY-LICENSES.html (the
#           "prepare" job of .github/workflows/release.yml)
#   OUT     folder the packages are written to
#
# VERSION and BIN (the program name from crates/strax-app/Cargo.toml) come
# from the environment, as the release workflow sets them. Run it from the
# repository root.
#
# All packages hold the same tree, an installation prefix in which the
# program finds its grammars and extensions (crates/strax-app/src/paths.rs):
#
#   bin/strax
#   share/strax/grammars/
#   share/strax/extensions/
#   share/applications/strax.desktop
#   share/icons/hicolor/<size>/apps/strax.png
#
# The tarball adds LICENSE and THIRD-PARTY-LICENSES.html at the top; the
# AppImage keeps them in share/doc/strax. deb and rpm are described in
# packaging/linux/nfpm.yaml.

set -euo pipefail

binary=$1 arch=$2 common=$3 out=$4
: "${VERSION:?}" "${BIN:?}"

# appimagetool, the AppImage runtime and nFPM in fixed versions, checked
# against the SHA-256 sums GitHub lists for the release files.
appimagetool_url=https://github.com/AppImage/appimagetool/releases/download/1.9.1
runtime_url=https://github.com/AppImage/type2-runtime/releases/download/20251108
nfpm_version=2.44.1
nfpm_url=https://github.com/goreleaser/nfpm/releases/download/v$nfpm_version
declare -A sha256=(
    [appimagetool-x86_64.AppImage]=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
    [appimagetool-aarch64.AppImage]=f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158
    [runtime-x86_64]=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
    [runtime-aarch64]=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444
    [nfpm_2.44.1_Linux_x86_64.tar.gz]=c9dbdb62bece673053f8a5a002fc26e392b16f239ee23970a0dba506d967dbbd
    [nfpm_2.44.1_Linux_arm64.tar.gz]=2264e8d533184df26f4b94fd0ee538b860ff9c1b0d0ff592acd7191f2b677e46
)

# Downloads a file into the tool cache once and checks its sum every time.
fetch() {
    local url=$1 name=$2
    local file="$tools/$name"
    if [ ! -f "$file" ]; then
        curl --fail --location --silent --show-error --output "$file.part" "$url/$name"
        mv "$file.part" "$file"
    fi
    if ! echo "${sha256[$name]}  $file" | sha256sum --check --status; then
        echo "$name: checksum mismatch, deleted; run again" >&2
        rm -f "$file"
        exit 1
    fi
    echo "$file"
}

# The installation tree described above.
prefix_tree() {
    local prefix=$1
    install -Dm755 "$binary" "$prefix/bin/$BIN"
    mkdir -p "$prefix/share/$BIN"
    for resource in grammars extensions; do
        cp -R "$common/$resource" "$prefix/share/$BIN/$resource"
        find "$prefix/share/$BIN/$resource" -type f -exec chmod 644 {} +
    done
    install -Dm644 "assets/linux/$BIN.desktop" "$prefix/share/applications/$BIN.desktop"
    for icon in assets/icon/hicolor/*/apps/"$BIN".*; do
        install -Dm644 "$icon" "$prefix/share/icons/${icon#assets/icon/}"
    done
}

name="$BIN-$VERSION-linux-$arch"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tools="${XDG_CACHE_HOME:-$HOME/.cache}/strax-packaging"
mkdir -p "$out" "$tools"
# Archive times from the commit, so the same commit gives the same tarball.
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}

# Portable tarball.
root="$work/$name"
prefix_tree "$root"
install -m644 LICENSE "$common/THIRD-PARTY-LICENSES.html" "$root/"
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$SOURCE_DATE_EPOCH" \
    -C "$work" -cf - "$name" | xz -9 --threads=0 > "$out/$name.tar.xz"

# AppImage. AppRun is a link to the program, so the program sees its real
# path inside the mounted image and finds ../share/strax/grammars and
# ../share/strax/extensions.
appdir="$work/AppDir"
prefix_tree "$appdir/usr"
install -Dm644 -t "$appdir/usr/share/doc/$BIN" LICENSE "$common/THIRD-PARTY-LICENSES.html"
ln -s "usr/bin/$BIN" "$appdir/AppRun"
cp "assets/linux/$BIN.desktop" "$appdir/"
cp "assets/icon/hicolor/256x256/apps/$BIN.png" "$appdir/"
ln -s "$BIN.png" "$appdir/.DirIcon"

appimagetool=$(fetch "$appimagetool_url" "appimagetool-$(uname -m).AppImage")
runtime=$(fetch "$runtime_url" "runtime-$arch")
chmod +x "$appimagetool"
# Lets AppImage updaters (AppImageUpdate, Gear Lever) find newer releases.
repository=${GITHUB_REPOSITORY:-rellit/strax}
update="gh-releases-zsync|${repository%/*}|${repository#*/}|latest|$BIN-*-linux-$arch.AppImage.zsync"
# Without FUSE (containers, CI) the tool unpacks itself instead of mounting.
(
    cd "$out"
    ARCH=$arch APPIMAGE_EXTRACT_AND_RUN=1 "$appimagetool" --no-appstream \
        --runtime-file "$runtime" --updateinformation "$update" \
        "$appdir" "$name.AppImage"
)

# deb and rpm from the tree of the tarball.
case $(uname -m) in
    aarch64 | arm64) nfpm_host=arm64 ;;
    *) nfpm_host=x86_64 ;;
esac
case $arch in
    aarch64) nfpm_arch=arm64 ;;
    x86_64) nfpm_arch=amd64 ;;
    *) echo "no deb and rpm architecture for $arch" >&2; exit 1 ;;
esac
nfpm_archive=$(fetch "$nfpm_url" "nfpm_${nfpm_version}_Linux_$nfpm_host.tar.gz")
tar -C "$work" -xzf "$nfpm_archive" nfpm
mkdir "$work/formats"
for format in deb rpm; do
    echo "$format" > "$work/formats/$format"
    NFPM_ARCH=$nfpm_arch VERSION=$VERSION TREE=$root FORMATS=$work/formats \
        "$work/nfpm" package -f packaging/linux/nfpm.yaml -p "$format" -t "$out/"
done

ls -l "$out"
