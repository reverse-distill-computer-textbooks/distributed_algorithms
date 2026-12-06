#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/dist-cuts.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
python3 cuts.py >"$tmp/python.txt"
rustc --edition=2021 -D warnings cuts.rs -o "$tmp/cuts"
"$tmp/cuts" >"$tmp/rust.txt"
diff -u "$tmp/python.txt" "$tmp/rust.txt"
cat "$tmp/python.txt"
