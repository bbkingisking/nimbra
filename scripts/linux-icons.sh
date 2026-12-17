#!/usr/bin/env bash
# Makes the Linux app icons: linux/icons/<size>x<size>/com.riangle.nimbra.png, the hicolor
# sizes the desktop file, the .deb and the tarball install.
#
#   scripts/linux-icons.sh              # on a Mac with Xcode's Icon Composer
#   scripts/linux-icons.sh <icon.png>   # anywhere else: a square PNG of 512 px or more
#
# On a Mac the picture comes from the app icon itself (assets/AppIcon.icon), drawn by Icon
# Composer with the same margin as the Dock's, as scripts/app-icons.py does. The PNGs are
# committed, so this only needs to run again when the icon changes.
# Needs ImageMagick: `magick` (ImageMagick 7) or `convert` (ImageMagick 6, as on Ubuntu).
set -euo pipefail
cd "$(dirname "$0")/.."

SIZES=(16 32 48 64 128 256 512)
OUT=linux/icons
ICTOOL="/Applications/Xcode.app/Contents/Applications/Icon Composer.app/Contents/Executables/ictool"
# The icon in a 1024 px picture, with the margin a Dock icon has (824 of 1024).
MASTER=1024
BODY=824

if command -v magick >/dev/null; then
  im() { magick "$@"; }
  width_of() { magick identify -format '%w' "$1"; }
elif command -v convert >/dev/null; then
  im() { convert "$@"; }
  width_of() { identify -format '%w' "$1"; }
else
  echo "error: ImageMagick (magick or convert) is needed" >&2
  exit 1
fi

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
master="$scratch/master.png"

if [ $# -ge 1 ]; then
  source_png="$1"
  [ -f "$source_png" ] || { echo "error: no such file: $source_png" >&2; exit 1; }
  width="$(width_of "$source_png")"
  if [ "$width" -lt 512 ]; then
    echo "error: $source_png is $width px wide; the 512 px icon needs 512 or more" >&2
    exit 1
  fi
  cp "$source_png" "$master"
elif [ -x "$ICTOOL" ]; then
  "$ICTOOL" assets/AppIcon.icon --export-image --output-file "$master" \
    --platform macOS --rendition Default --width "$BODY" --height "$BODY" --scale 1 >/dev/null
  # Icon Composer draws the icon edge to edge; the margin goes around it.
  im "$master" -background none -gravity center -extent "${MASTER}x${MASTER}" "PNG32:$master"
else
  echo "error: Icon Composer not found; pass a PNG of the icon (512 px or more)" >&2
  exit 1
fi

for size in "${SIZES[@]}"; do
  dir="$OUT/${size}x${size}"
  mkdir -p "$dir"
  # 8-bit RGBA, no timestamps, so the same icon makes the same bytes.
  im "$master" -filter Lanczos -resize "${size}x${size}" -strip \
    -define png:exclude-chunks=date,time "PNG32:$dir/com.riangle.nimbra.png"
  echo "$dir/com.riangle.nimbra.png"
done
