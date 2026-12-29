#!/bin/sh
set -eu

version='@VERSION@'
release="https://github.com/Pleand-inc/hivemind/releases/download/v$version"
notices=THIRD-PARTY-NOTICES.txt
sums=SHA256SUMS
folder_of_the_program="$HOME/.local/bin"
folder_of_the_notices="$HOME/.local/share/doc/hivemind"
place="$folder_of_the_program/hivemind"
try=
new_notices=
made=

fail() {
  printf 'hivemind %s was not installed: %s\n' "$version" "$1" >&2
  exit 1
}

leave_nothing_of_the_try() {
  if [ -n "$try" ]; then rm -rf "$try"; fi
  if [ -n "$new_notices" ]; then rm -f "$new_notices"; fi
  printf '%s' "$made" | while IFS= read -r folder; do
    rmdir "$folder" 2> /dev/null || true
  done
}

look_at_the_computer() {
  case $(uname -s) in
    Linux) ;;
    Darwin) fail "this computer runs macOS, and this script is for Linux. Install the package $release/hivemind-macos.pkg" ;;
    *) fail "there is no program for the system $(uname -s)" ;;
  esac
  case $(uname -m) in
    x86_64 | amd64) archive=hivemind-linux-amd64.tar.gz ;;
    aarch64 | arm64) archive=hivemind-linux-arm64.tar.gz ;;
    *) fail "there is no program for the processor $(uname -m)" ;;
  esac
}

look_at_the_place() {
  for file in "$place" "$folder_of_the_notices/$notices"; do
    if [ -d "$file" ]; then fail "a folder stands at $file"; fi
  done
}

make_the_folder() {
  if [ -d "$1" ]; then return; fi
  make_the_folder "$(dirname "$1")"
  mkdir "$1" || fail "the folder $1 cannot be made"
  made="$1
$made"
}

open_the_try() {
  make_the_folder "$folder_of_the_program"
  try=$(mktemp -d "$folder_of_the_program/.hivemind.XXXXXX") ||
    fail "the folder $folder_of_the_program cannot be written"
  make_the_folder "$folder_of_the_notices"
  new_notices=$(mktemp "$folder_of_the_notices/.$notices.XXXXXX") ||
    fail "the folder $folder_of_the_notices cannot be written"
}

download() {
  curl --fail --silent --show-error --location --proto '=https' --retry 3 \
    --output "$try/$1" "$release/$1" ||
    fail "the download of $release/$1 failed"
}

compare_with_the_checksum() {
  expected=$(sed -n "s/^\([0-9a-f]\{64\}\)  $archive\$/\1/p" "$try/$sums")
  if [ -z "$expected" ]; then fail "$sums holds no line for $archive"; fi
  found=$(sha256sum < "$try/$archive")
  if [ "${found%% *}" != "$expected" ]; then
    fail "the checksum of $archive differs from its line in $sums"
  fi
}

unpack() {
  mkdir "$try/unpacked"
  tar -xzof "$try/$archive" -C "$try/unpacked" ||
    fail "the archive $archive cannot be unpacked"
  for file in hivemind "$notices"; do
    if [ ! -f "$try/unpacked/$file" ]; then
      fail "the file $file is missing in the archive $archive"
    fi
  done
  chmod 755 "$try/unpacked/hivemind"
}

start_the_program_once() {
  said=$({ "$try/unpacked/hivemind" --version < /dev/null; } 2>&1) || {
    case $said in
      *GLIBC_* | *libc.so*) fail "the program does not start: $said
It needs the C library of Ubuntu 24.04 or a newer one. On an older system, build hivemind as its README says." ;;
      *) fail "the program does not start: $said" ;;
    esac
  }
  if [ "$said" != "hivemind $version" ]; then
    fail "the program in $archive is of another version: it says $said"
  fi
}

put_in_place() {
  cat "$try/unpacked/$notices" > "$new_notices" ||
    fail "the folder $folder_of_the_notices cannot be written"
  chmod 644 "$new_notices"
  mv -f "$new_notices" "$folder_of_the_notices/$notices"
  mv -f "$try/unpacked/hivemind" "$place"
  made=
}

say_where_it_is() {
  echo "hivemind $version is installed as $place"
  found=$(command -v hivemind || true)
  if [ -z "$found" ]; then
    echo "$folder_of_the_program is not in PATH, so the shell does not find it under the name hivemind"
  elif ! [ "$found" -ef "$place" ]; then
    echo "The shell finds another program under the name hivemind: $found"
  fi
}

install_hivemind() {
  look_at_the_computer
  look_at_the_place
  trap leave_nothing_of_the_try EXIT
  trap 'exit 129' HUP
  trap 'exit 130' INT
  trap 'exit 143' TERM
  open_the_try
  download "$sums"
  download "$archive"
  compare_with_the_checksum
  unpack
  start_the_program_once
  put_in_place
  say_where_it_is
}

install_hivemind
