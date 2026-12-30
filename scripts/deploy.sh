#!/bin/sh
# Builds everything and puts the website and the download online.
set -eu
cd "$(dirname "$0")/.."
scripts/build.sh
cd web
npx wrangler pages deploy dist --project-name porthog --branch main
