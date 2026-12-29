#!/bin/sh
set -eu

if [ "$#" -ne 5 ]; then
  echo "usage: build-pkg.sh <program for arm64> <program for x86-64> <notices> <version> <folder>" >&2
  exit 2
fi
program_for_arm64=$1
program_for_x86_64=$2
notices=$3
version=$4
folder=$5
beside=$(dirname "$0")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir "$work/scripts"
lipo -create -output "$work/scripts/hivemind" "$program_for_arm64" "$program_for_x86_64"
chmod 755 "$work/scripts/hivemind"
codesign --force --sign - "$work/scripts/hivemind"
cp "$notices" "$work/scripts/THIRD-PARTY-NOTICES.txt"
cp "$beside/postinstall" "$work/scripts/postinstall"
chmod 755 "$work/scripts/postinstall"

pkgbuild --nopayload --scripts "$work/scripts" --identifier com.github.pleand-inc.hivemind \
  --version "$version" "$work/hivemind.pkg"
sed "s/@VERSION@/$version/" "$beside/distribution.xml" > "$work/distribution.xml"
mkdir -p "$folder"
productbuild --distribution "$work/distribution.xml" --package-path "$work" "$folder/hivemind-macos.pkg"
