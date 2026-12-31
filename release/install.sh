#!/bin/sh
set -eu

version='@VERSION@'
release="https://github.com/Pleand-inc/hivemind/releases/download/v$version"
notices=THIRD-PARTY-NOTICES.txt
sums=SHA256SUMS
program_of_a_package=/usr/local/bin/hivemind
notices_of_a_package=/usr/local/share/doc/hivemind
folder_of_the_place="$HOME/.local/bin"
place="$folder_of_the_place/hivemind"
old_folder_of_the_notices="$HOME/.local/share/doc/hivemind"
own="$HOME/.local/share/hivemind"
versions="$own/versions"
folder="$versions/$version"
mark="$own/installing"
try="$own/new"
folder_of_the_new_link="$folder_of_the_place/.hivemind-installing"
archive=
marked=
brought=
made=

fail() {
  printf 'hivemind %s was not installed: %s\n' "$version" "$1" >&2
  exit 1
}

leave_nothing_of_the_try() {
  if [ -n "$marked" ]; then
    rm -rf "$try" "$folder_of_the_new_link"
    if [ -n "$brought" ] && [ "$(readlink "$place")" != "$folder/hivemind" ]; then
      rm -rf "$folder"
    fi
    rm -f "$mark"
  fi
  printf '%s' "$made" | while IFS= read -r each; do
    rmdir "$each" 2> /dev/null || true
  done
}

look_at_the_version_of_macos() {
  found=$(SYSTEM_VERSION_COMPAT=0 sw_vers -productVersion)
  if ! [ "${found%%.*}" -ge 11 ]; then
    fail "this computer runs macOS $found, and hivemind needs macOS 11.0 or a newer one"
  fi
}

look_at_the_computer() {
  system=$(uname -s)
  processor=$(uname -m)
  case $processor in
    x86_64 | amd64) archive=hivemind-linux-amd64.tar.gz ;;
    aarch64 | arm64) archive=hivemind-linux-arm64.tar.gz ;;
    *) fail "there is no program for the processor $processor" ;;
  esac
  case $system in
    Linux) ;;
    Darwin)
      look_at_the_version_of_macos
      archive=hivemind-macos.tar.gz
      ;;
    *) fail "there is no program for the system $system" ;;
  esac
}

look_at_the_place() {
  for file in "$place" "$folder/hivemind" "$folder/$notices"; do
    if [ -d "$file" ]; then fail "a folder stands at $file"; fi
  done
}

look_which_version_is_in_use() {
  before=
  if ! [ -L "$place" ]; then return; fi
  named=$(readlink "$place")
  case $named in
    "$versions"/*/hivemind) before=${named#"$versions/"} before=${before%/hivemind} ;;
  esac
  case $before in
    */*) before= ;;
  esac
}

is_whole() {
  [ -f "$folder/$notices" ] && [ -x "$folder/hivemind" ] &&
    [ "$("$folder/hivemind" --version < /dev/null 2> /dev/null)" = "hivemind $version" ]
}

make_the_folder() {
  if [ -d "$1" ]; then return; fi
  make_the_folder "$(dirname "$1")"
  mkdir "$1" || fail "the folder $1 cannot be made"
  made="$1
$made"
}

mark_this_installation() {
  if ln -s "$$" "$mark" 2> /dev/null; then
    marked=yes
    return
  fi
  if ! [ -L "$mark" ]; then fail "the folder $own cannot be written"; fi
  if kill -0 "$(readlink "$mark")" 2> /dev/null; then
    fail "another installation runs. When none runs, delete the file $mark"
  fi
  rm -f "$mark"
  ln -s "$$" "$mark" || fail "the file $mark cannot be written"
  marked=yes
}

open_the_try() {
  make_the_folder "$folder_of_the_place"
  make_the_folder "$own"
  mark_this_installation
  make_the_folder "$versions"
  if ! [ -w "$versions" ]; then fail "the folder $versions cannot be written"; fi
  rm -rf "$try" "$folder_of_the_new_link"
  mkdir "$folder_of_the_new_link" ||
    fail "the folder $folder_of_the_place cannot be written"
  ln -s "$folder/hivemind" "$folder_of_the_new_link/hivemind"
  mkdir "$try" "$try/unpacked" "$try/version" || fail "the folder $own cannot be written"
}

download() {
  curl --fail --silent --show-error --location --proto '=https' --retry 3 \
    --output "$try/$1" "$release/$1" ||
    fail "the download of $release/$1 failed"
}

checksum_of() {
  if command -v sha256sum > /dev/null; then
    sha256sum < "$1"
  else
    shasum --algorithm 256 < "$1"
  fi
}

compare_with_the_checksum() {
  expected=$(sed -n "s/^\([0-9a-f]\{64\}\)  $archive\$/\1/p" "$try/$sums")
  if [ -z "$expected" ]; then fail "$sums holds no line for $archive"; fi
  found=$(checksum_of "$try/$archive")
  if [ "${found%% *}" != "$expected" ]; then
    fail "the checksum of $archive differs from its line in $sums"
  fi
}

unpack() {
  tar -xzof "$try/$archive" -C "$try/unpacked" ||
    fail "the archive $archive cannot be unpacked"
  for file in hivemind "$notices"; do
    if [ ! -f "$try/unpacked/$file" ]; then
      fail "the file $file is missing in the archive $archive"
    fi
  done
  chmod 755 "$try/unpacked/hivemind"
  chmod 644 "$try/unpacked/$notices"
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

put_the_version_on_the_computer() {
  if [ -d "$folder" ]; then
    to=$folder
  else
    to=$try/version
  fi
  for file in "$notices" hivemind; do
    mv -f "$try/unpacked/$file" "$to/$file" || fail "the folder $to cannot be written"
  done
  if [ "$to" = "$folder" ]; then return; fi
  brought=yes
  mv "$to" "$folder" || fail "the folder $versions cannot be written"
}

bring_the_version() {
  download "$sums"
  download "$archive"
  compare_with_the_checksum
  unpack
  start_the_program_once
  put_the_version_on_the_computer
}

put_in_use() {
  mv -f "$folder_of_the_new_link/hivemind" "$place" ||
    fail "the folder $folder_of_the_place cannot be written"
  brought=
}

delete_what_is_no_longer_used() {
  for each in "$versions"/*; do
    case $each in
      "$folder" | "$versions/$before") ;;
      *) rm -rf "$each" 2> /dev/null || echo "The folder $each cannot be deleted" >&2 ;;
    esac
  done
  rm -f "$old_folder_of_the_notices/$notices" 2> /dev/null ||
    echo "The file $old_folder_of_the_notices/$notices cannot be deleted" >&2
  rmdir "$old_folder_of_the_notices" 2> /dev/null || true
}

say_whether_the_shell_finds_it() {
  found=$(command -v hivemind || true)
  if [ -n "$found" ]; then
    if [ "$found" -ef "$place" ]; then return; fi
    echo "The shell finds another program under the name hivemind: $found"
  fi
  case ":$PATH:" in
    *":$folder_of_the_place:"*) return ;;
  esac
  echo "$folder_of_the_place is not in PATH. Put this line into the file that your shell reads at its start, such as ~/.zshrc or ~/.bashrc:"
  echo '  export PATH="$HOME/.local/bin:$PATH"'
}

tell_of_the_program_of_a_package() {
  if [ "$system" != Darwin ] || ! [ -e "$program_of_a_package" ]; then return; fi
  if [ "$program_of_a_package" -ef "$place" ]; then return; fi
  cat << END
A package of an earlier release put another hivemind at $program_of_a_package.
When the hook of Claude Code names that one, make it name the new one:
  $place hook add
When no session of Claude Code is open that began before, delete that one. Until then such a session goes on calling it:
  sudo rm -r $program_of_a_package $notices_of_a_package
END
}

install_hivemind() {
  look_at_the_computer
  look_at_the_place
  look_which_version_is_in_use
  if [ "$before" = "$version" ] && is_whole; then
    echo "hivemind $version is in use already as $place"
    say_whether_the_shell_finds_it
    tell_of_the_program_of_a_package
    return
  fi
  trap leave_nothing_of_the_try EXIT
  trap 'exit 129' HUP
  trap 'exit 130' INT
  trap 'exit 141' PIPE
  trap 'exit 143' TERM
  open_the_try
  look_which_version_is_in_use
  if ! is_whole; then bring_the_version; fi
  put_in_use
  echo "hivemind $version is installed as $place"
  if [ "$before" != "$version" ]; then
    delete_what_is_no_longer_used
    if [ -n "$before" ]; then
      echo "The version before stays on the computer. To go back to it: hivemind update $before"
    fi
  fi
  say_whether_the_shell_finds_it
  tell_of_the_program_of_a_package
}

install_hivemind
