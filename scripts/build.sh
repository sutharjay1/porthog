#!/bin/sh
# Builds everything: the browser view, the CLI that holds it, the download
# and the website. The result is in web/dist.
set -eu
cd "$(dirname "$0")/.."

(cd web && npm run build:ui)

# Panic messages hold source paths. Keep this computer's folders out of them.
RUSTFLAGS="--remap-path-prefix=$HOME=/build" \
  cargo build --release --locked --manifest-path cli/Cargo.toml

out=web/public/download
file=porthog-macos-arm64.tar.gz
mkdir -p "$out"
COPYFILE_DISABLE=1 tar --no-xattrs --uid 0 --gid 0 --uname root --gname wheel \
  -czf "$out/$file" -C cli/target/release porthog
(cd "$out" && shasum -a 256 "$file" >"$file.sha256")

(cd web && npm run build)
