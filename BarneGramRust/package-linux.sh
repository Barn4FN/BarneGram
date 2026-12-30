#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
base=out/Release
release=BarneGram-v1.1.0-linux-x86_64
mkdir -p dist
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
mkdir -p "$stage/BarneGram/TelegramHelpers"
for file in BarneGram TelegramHelpers/TelegramWidgetHelper Updater; do
    test -x "$base/$file"
    readelf -h "$base/$file" | grep -q 'Advanced Micro Devices X86-64'
    install -m755 "$base/$file" "$stage/BarneGram/$file"
done
cp LICENSE LEGAL "$stage/BarneGram/"
cp Telegram/Resources/art/icon512@2x.png "$stage/BarneGram/BarneGram.png"
git rev-parse HEAD > dist/COMMIT
cp dist/COMMIT "$stage/BarneGram/"
tar -C "$stage" --sort=name --owner=0 --group=0 -cJf "dist/$release.tar.xz" BarneGram
cd dist
sha256sum "$release.tar.xz" > SHA256SUMS
sha256sum --check SHA256SUMS
