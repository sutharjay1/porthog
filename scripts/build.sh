#!/bin/sh
# Builds the browser view, the command that holds it and the website.
set -eu
cd "$(dirname "$0")/.."
(cd web && npm run build:ui)
cargo build --release --locked --manifest-path cli/Cargo.toml
(cd web && npm run build)
