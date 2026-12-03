#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
platform=$(uname -s)
if [[ "$platform" != "${1:-$platform}" || ( "$platform" != Darwin && "$platform" != Linux ) ]]; then
  echo "Run the packaging command on its target OS (Darwin or Linux)." >&2
  exit 1
fi
cargo build --locked --release --target-dir target
stage=$(mktemp -d target/package.XXXXXXXX)
trap 'rm -rf -- "$stage"' EXIT
if [[ "$platform" == Darwin ]]; then
  product=SoundPlayer.app
  bundle="$stage/$product/Contents"
  binary="$bundle/MacOS/SoundPlayer"
  resources="$bundle/Resources"
else
  product=SoundPlayer
  binary="$stage/$product/soundplayer"
  resources="$stage/$product"
fi
mkdir -p "$(dirname "$binary")" "$resources/licenses"
cp target/release/soundplayer-library "$binary"
cp LICENSE "$resources/"
cp native/vendor/jszip/LICENSE.markdown "$resources/licenses/JSZip.md"
cp native/vendor/material-icons/LICENSE "$resources/licenses/Material-Icons.txt"
if [[ "$platform" == Darwin ]]; then
  cp native/icons/icon.png "$resources/"
  version=$(plutil -extract version raw native/tauri.conf.json)
  plutil -create xml1 "$bundle/Info.plist"
  for item in CFBundleExecutable:SoundPlayer CFBundleName:SoundPlayer CFBundleIdentifier:com.soundplayer.app CFBundlePackageType:APPL CFBundleShortVersionString:"$version" CFBundleVersion:"$version"; do
    plutil -insert "${item%%:*}" -string "${item#*:}" "$bundle/Info.plist"
  done
  codesign --force --sign - "$stage/$product"
  codesign --verify --strict "$stage/$product"
fi
tar -C "$stage" -czf "$stage/SoundPlayer.tar.gz" "$product"
mv "$stage/SoundPlayer.tar.gz" target/SoundPlayer.tar.gz
