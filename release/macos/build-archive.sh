#!/bin/sh
set -eu

if [ "$#" -ne 4 ]; then
  echo "usage: build-archive.sh <program for arm64> <program for x86-64> <notices> <folder>" >&2
  exit 2
fi
program_for_arm64=$1
program_for_x86_64=$2
notices=$3
folder=$4
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

lipo -create -output "$work/hivemind" "$program_for_arm64" "$program_for_x86_64"
chmod 755 "$work/hivemind"
codesign --force --sign - "$work/hivemind"
install -m 644 "$notices" "$work/THIRD-PARTY-NOTICES.txt"

mkdir -p "$folder"
tar -czf "$folder/hivemind-macos.tar.gz" --no-mac-metadata --no-xattrs \
  --uid 0 --gid 0 --numeric-owner -C "$work" hivemind THIRD-PARTY-NOTICES.txt
