#!/bin/sh
# All Linux measurements behind docs/SPIKE-REPORT.md (docs/spike/GOAL-SPIKE.md, Z6). Opens and
# closes about 300 windows in 5-10 minutes; do not use the desktop meanwhile.
# Results: docs/spike/results-linux-*.md
set -eu
cd "$(dirname "$0")/../.."
cargo xtask gen-testdata
cargo build --release -p strax-app
bench="cargo xtask bench-startup --no-build"
evict='python3 -I docs/spike/evict-cache.py "$1" "$2"'
generated=testdata/generated

# 100 KB with many scripts (the GOAL file), warm, 20 runs each.
$bench --renderer software
$bench --renderer gpu
# 100 KB ASCII: the same without font fallback.
$bench --renderer software --file $generated/log-100k.log
$bench --renderer gpu --file $generated/log-100k.log
WGPU_BACKEND=vulkan,gl $bench --renderer gpu --file $generated/log-100k.log --label vulkan-gl
# 100 MB log.
$bench --renderer software --file $generated/log-100mb.log
$bench --renderer gpu --file $generated/log-100mb.log
# Which scripts cost what (font fallback).
for script in latin greek-cyrillic emoji cjk; do
    $bench --renderer software --runs 10 --file $generated/scripts-$script.txt
done
# Cold start approximation: the files are dropped from the page cache first.
$bench --renderer software --runs 10 --label kalt --before "$evict"
$bench --renderer software --runs 10 --file $generated/log-100k.log --label kalt --before "$evict"
$bench --renderer gpu --runs 10 --file $generated/log-100k.log --label kalt --before "$evict"
# Without the system font scan: only the editor font is known.
sh docs/spike/only-editor-font.sh
export FONTCONFIG_FILE="$PWD/$generated/editor-font.conf"
$bench --renderer software --file $generated/log-100k.log --label nur-editorschrift
$bench --renderer gpu --file $generated/log-100k.log --label nur-editorschrift
$bench --renderer software --runs 10 --file $generated/log-100k.log --label kalt-nur-editorschrift --before "$evict"
$bench --renderer gpu --runs 10 --file $generated/log-100k.log --label kalt-nur-editorschrift --before "$evict"
