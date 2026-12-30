#!/bin/sh
# Draws the PNG icons from the SVGs here. Needs librsvg (brew install librsvg).
set -eu
cd "$(dirname "$0")"
rsvg-convert -w 256 -h 256 icon.svg -o ../web/public/icon.png
cp ../web/public/icon.png ../web/src/ui/public/icon.png
rsvg-convert -w 180 -h 180 icon-square.svg -o ../web/public/apple-touch-icon.png
rsvg-convert -w 1024 -h 1024 icon.svg -o icon-1024.png
