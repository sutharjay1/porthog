#!/bin/sh
# Packs a built program for the installer: pack.sh <program> <name>, where the
# name is the system and the processor, such as linux-x86_64.
set -eu
program=$1
out="$(cd "$(dirname "$0")/.." && pwd)/web/public/download"
mkdir -p "$out"
case $2 in
  windows-*)
    file="porthog-$2.zip"
    (cd "$(dirname "$program")" && python3 -m zipfile -c porthog.zip porthog.exe)
    mv "$(dirname "$program")/porthog.zip" "$out/$file"
    ;;
  *)
    file="porthog-$2.tar.gz"
    COPYFILE_DISABLE=1 tar -czf "$out/$file" -C "$(dirname "$program")" porthog
    ;;
esac
# porthog upgrade reads this one.
sed -n 's/^version = "\(.*\)"/\1/p' "$(dirname "$0")/../cli/Cargo.toml" | head -1 >"$out/version.txt"
cd "$out"
if command -v sha256sum >/dev/null; then sha256sum "$file"; else shasum -a 256 "$file"; fi >"$file.sha256"
