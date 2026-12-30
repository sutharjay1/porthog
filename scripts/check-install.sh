#!/bin/sh
# Installs the packed program from a local copy of the website.
set -eu
cd "$(dirname "$0")/../web/public"
temp="$(mktemp -d)"
python3 -m http.server 8765 --bind 127.0.0.1 >/dev/null 2>&1 &
server=$!
trap 'kill $server; rm -rf "$temp"' EXIT
export PORTHOG_SITE=http://127.0.0.1:8765 PORTHOG_DIR="$temp/bin"
until curl -fs "$PORTHOG_SITE/install.sh" -o "$temp/install.sh"; do sleep 0.2; done

sh "$temp/install.sh"
"$PORTHOG_DIR/porthog" --version

# A damaged download must not be installed.
rm "$PORTHOG_DIR/porthog"
for file in download/*.tar.gz; do
  cp "$file" "$temp/keep"
  echo damaged >>"$file"
  if sh "$temp/install.sh"; then installed=yes; else installed=no; fi
  mv "$temp/keep" "$file"
  test $installed = no
done
test ! -e "$PORTHOG_DIR/porthog"
echo "The installer works"
