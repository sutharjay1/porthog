#!/bin/sh
# Puts the website online with the downloads of the current version. Pushing
# a tag such as v0.2.0 builds those on GitHub.
set -eu
cd "$(dirname "$0")/../web"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' ../cli/Cargo.toml | head -1)"
rm -rf public/download
gh release download "v$version" --repo sutharjay1/porthog --dir public/download
(cd public/download && for file in *.sha256; do shasum -a 256 -c "$file"; done)
npm run build
npx wrangler pages deploy dist --project-name porthog --branch main
