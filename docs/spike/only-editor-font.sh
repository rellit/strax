#!/bin/sh
# Prepares a font configuration that contains only the editor font, to measure
# a start without the system font scan (Linux, experiment for Z6):
#
#   sh docs/spike/only-editor-font.sh
#   FONTCONFIG_FILE=$PWD/testdata/generated/editor-font.conf cargo xtask bench-startup ...
#
# fontdb (used by iced through cosmic-text) then reads only this directory
# instead of all system fonts. Characters missing from the editor font show
# as boxes; the experiment is meant for ASCII files.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
dir="$root/testdata/generated/editor-font"
font=$(fc-match -f '%{file}' 'JetBrains Mono:style=Regular')
rm -rf "$dir"
mkdir -p "$dir"
ln -s "$font" "$dir/"
cat > "$root/testdata/generated/editor-font.conf" <<CONF
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <dir>$dir</dir>
</fontconfig>
CONF
echo "editor font: $font"
echo "export FONTCONFIG_FILE=$root/testdata/generated/editor-font.conf"
