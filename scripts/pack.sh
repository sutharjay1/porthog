#!/bin/sh
# Packs a built program for the installer: pack.sh <program> <name>, where the
# name is the system and the processor, such as linux-x86_64.
set -eu
program=$1
out="$(cd "$(dirname "$0")/.." && pwd)/web/public/download"
file="porthog-$2.tar.gz"
mkdir -p "$out"
COPYFILE_DISABLE=1 tar -czf "$out/$file" -C "$(dirname "$program")" porthog
cd "$out"
if command -v sha256sum >/dev/null; then sha256sum "$file"; else shasum -a 256 "$file"; fi >"$file.sha256"
