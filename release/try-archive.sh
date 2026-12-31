#!/bin/sh
set -eu

if [ "$#" -ne 3 ]; then
  echo "usage: try-archive.sh <install script> <archive> <notices>" >&2
  exit 2
fi
install_script=$1
archive=$2
notices=$3
name=$(basename "$archive")
temporary=${TMPDIR:-/tmp}
temporary=${temporary%/}
home=
work=$(mktemp -d "$temporary/hivemind-archive.XXXXXX")

leave_only_a_home_with_the_program() {
  status=$?
  rm -rf "$work"
  if [ "$status" -ne 0 ] && [ -n "$home" ]; then rm -rf "$home"; fi
}

fail() {
  echo "$name cannot be released: $1" >&2
  exit 1
}

each_name_in_the_archive() {
  case $(tar --version) in
    bsdtar*) tar --options '!mac-ext' -tzf "$archive" ;;
    *) tar -tzf "$archive" ;;
  esac
}

look_into_the_archive() {
  names=$(each_name_in_the_archive | LC_ALL=C sort)
  if [ "$names" != "THIRD-PARTY-NOTICES.txt
hivemind" ]; then
    fail "it does not hold the program and the notices alone, but: $names"
  fi
  mkdir "$work/unpacked"
  tar -xzf "$archive" -C "$work/unpacked"
  if ! [ -x "$work/unpacked/hivemind" ]; then fail "its program cannot be executed"; fi
  cmp "$notices" "$work/unpacked/THIRD-PARTY-NOTICES.txt" >&2 ||
    fail "its notices are not those of the release"
}

serve_the_files_of_the_build() {
  mkdir "$work/served" "$work/programs"
  cp "$archive" "$work/served/$name"
  (cd "$work/served" && shasum --algorithm 256 "$name" > SHA256SUMS)
  {
    echo '#!/bin/sh'
    cat << 'END'
set -eu
file=
previous=
for word; do
  if [ "$previous" = --output ]; then file=$word; fi
  previous=$word
done
cp "$(dirname "$0")/../served/${word##*/}" "$file"
END
  } > "$work/programs/curl"
  chmod 755 "$work/programs/curl"
}

install_it() {
  env -i HOME="$home" PATH="$work/programs:/usr/bin:/bin:/usr/sbin:/sbin" \
    sh "$install_script" >&2 || fail "its installation failed"
}

trap leave_only_a_home_with_the_program EXIT
look_into_the_archive
serve_the_files_of_the_build
home=$(mktemp -d "$temporary/hivemind-home.XXXXXX")
install_it
echo "$home"
