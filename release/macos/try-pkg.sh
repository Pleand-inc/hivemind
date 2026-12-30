#!/bin/bash
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: try-pkg.sh <package> <notices> <version>" >&2
  exit 2
fi
if [ "${GITHUB_ACTIONS:-}" != true ]; then
  echo "try-pkg.sh moves folders of /usr/local away and installs as root. It runs on a runner of GitHub alone" >&2
  exit 2
fi
package=$PWD/$1
notices=$PWD/$2
version=$3
release=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
user=$(id -un)
place=/usr/local/bin/hivemind
folder_of_the_notices=/usr/local/share/doc/hivemind
place_of_the_notices=$folder_of_the_notices/THIRD-PARTY-NOTICES.txt
folders=(/usr/local /usr/local/bin /usr/local/share /usr/local/share/doc)
export HOME=$work/home PATH=/usr/bin:/bin:/usr/sbin:/sbin
mkdir "$HOME"

is() {
  if [ "$2" != "$3" ]; then
    printf '%s is\n%s\nand not\n%s\n' "$1" "$2" "$3" >&2
    exit 1
  fi
}

rights_of() {
  stat -f '%Su %Lp' "$1"
}

installs() {
  sudo installer -pkg "$1" -target /
}

fails_to_install() {
  if installs "$1"; then
    echo "the installation did not fail" >&2
    exit 1
  fi
}

holds_the_version() {
  is "the version at the place" "$("$place" --version)" "hivemind $1"
}

holds_the_released_program() {
  if [ -L "$place" ]; then
    echo "a link stands at the place" >&2
    exit 1
  fi
  holds_the_version "$version"
  is "the program" "$(rights_of "$place")" "root 755"
  is "the notices" "$(rights_of "$place_of_the_notices")" "root 644"
  cmp "$notices" "$place_of_the_notices"
  is "the folder of the notices" "$(ls -A "$folder_of_the_notices")" THIRD-PARTY-NOTICES.txt
}

takes_away() {
  sudo rm -rf "$place" "$folder_of_the_notices"
}

makes_a_package_of() {
  local other=$work/$1
  mkdir "$other"
  printf '#include <stdio.h>\n#include <string.h>\n#include <unistd.h>\nint main(int count, char **words) {\n  if (count > 1 && strcmp(words[1], "wait") == 0) return (int)sleep(600);\n  return puts("hivemind %s") < 0;\n}\n' "$1" > "$other/hivemind.c"
  cc -arch arm64 -o "$other/arm64" "$other/hivemind.c"
  cc -arch x86_64 -o "$other/x86_64" "$other/hivemind.c"
  echo "the notices of $1" > "$other/notices"
  sh "$release/macos/build-pkg.sh" "$other/arm64" "$other/x86_64" "$other/notices" "$1" "$other"
}

lines_of_the_readme() {
  awk -v heading="### $1" -v wanted="$2" '
    /^##/ { inside = $0 == heading }
    inside && /^```/ { open = !open; blocks += open; next }
    inside && open && blocks == wanted
  ' "$release/../README.md" | tee "$work/lines"
  [ -s "$work/lines" ]
}

commands_of_the_hooks() {
  sed -n 's/^ *"command": "\(.*\)",*$/\1/p' "$HOME/.claude/settings.json"
}

both_hooks_name() {
  is "the programs of the two hooks" "$(commands_of_the_hooks)" "$1"$'\n'"$1"
}

makes_a_package_of 0.0.1
makes_a_package_of 999.0.0
earlier=$work/0.0.1/hivemind-macos.pkg
newer=$work/999.0.0/hivemind-macos.pkg

echo "== A Mac without the folders"
for folder in bin share; do
  if [ -e "/usr/local/$folder" ]; then sudo mv "/usr/local/$folder" "/usr/local/$folder.aside"; fi
done
installs "$package"
holds_the_released_program
for folder in /usr/local/bin /usr/local/share /usr/local/share/doc "$folder_of_the_notices"; do
  is "$folder" "$(rights_of "$folder")" "root 755"
done
is "the processors of the program" "$(lipo -archs "$place")" "x86_64 arm64"

echo "== The signature of each half"
codesign --verify --strict --all-architectures "$place"
for half in arm64 x86_64; do
  codesign -dv --arch "$half" "$place" 2>&1 | tee "$work/said"
  grep -qFx 'Signature=adhoc' "$work/said"
  grep -qFx 'TeamIdentifier=not set' "$work/said"
done

echo "== A folder of a user"
sudo rm -rf /usr/local/bin /usr/local/share
for folder in bin share; do
  if [ -e "/usr/local/$folder.aside" ]; then sudo mv "/usr/local/$folder.aside" "/usr/local/$folder"; fi
done
sudo mkdir -p "${folders[@]}"
for folder in "${folders[@]}"; do
  if sudo chown "$user" "$folder"; then
    chmod 775 "$folder"
    echo "of the user" > "$folder/other"
    chmod 640 "$folder/other"
  else
    echo "macOS lets nobody give $folder to a user"
  fi
done
rights_of_the_folders() {
  stat -f '%N %Su:%Sg %Lp' "${folders[@]}"
  stat -f '%N %Su:%Sg %Lp' "${folders[@]/%//other}" 2>&1 || true
  cat "${folders[@]/%//other}" 2>&1 || true
}
before=$(rights_of_the_folders)
echo "$before"
installs "$package"
holds_the_released_program
is "what stands in the folders" "$(rights_of_the_folders)" "$before"

echo "== An update while the program runs"
installs "$earlier"
holds_the_version 0.0.1
file_before=$(stat -f %i "$place")
"$place" wait &
running=$!
installs "$package"
kill -0 "$running"
holds_the_released_program
if [ "$(stat -f %i "$place")" = "$file_before" ]; then
  echo "the place is the same file as before" >&2
  exit 1
fi
kill "$running"

echo "== The hook after an update, and an older release over a newer one"
"$place" hook add
installs "$newer"
holds_the_version 999.0.0
is "the notices of the newer version" "$(cat "$place_of_the_notices")" "the notices of 999.0.0"
both_hooks_name "$place"
installs "$package"
holds_the_released_program
is "the hooks as they are shown" "$("$place" hook show | sed -n 1,2p)" $'hook\t'"$place"$'\nleaving\t'"$place"

echo "== The line of the readme for a hook of another build"
mkdir "$work/build"
cp "$place" "$work/build/hivemind"
"$work/build/hivemind" hook add
both_hooks_name "$work/build/hivemind"
lines=$(lines_of_the_readme "When a hook names another build" 1)
PATH=$work/build:$PATH sh -c "$lines"
both_hooks_name "$place"

echo "== The lines of the readme that take the program away"
mkdir -p "$HOME/.hivemind"
echo '{"take": false}' > "$HOME/.hivemind/settings.json"
lines=$(lines_of_the_readme "Taking the program away" 1)
cp "$HOME/.claude/settings.json" "$work/settings"
echo '[]' > "$HOME/.claude/settings.json"
if sh -c "$lines"; then
  echo "the lines did not fail" >&2
  exit 1
fi
holds_the_released_program
cp "$work/settings" "$HOME/.claude/settings.json"
own_files=$(cd "$HOME/.hivemind" && find . -type f -exec shasum {} +)
sh -c "$lines"
is "the programs of the hooks" "$(commands_of_the_hooks)" ""
is "the files in ~/.hivemind" "$(cd "$HOME/.hivemind" && find . -type f -exec shasum {} +)" "$own_files"
for gone in "$place" "$folder_of_the_notices"; do
  if [ -e "$gone" ]; then
    echo "$gone is still there" >&2
    exit 1
  fi
done

echo "== A link at the place"
ln -s "$work/build/hivemind" "$place"
bytes=$(shasum < "$work/build/hivemind")
installs "$package"
holds_the_released_program
is "what the link named" "$(shasum < "$work/build/hivemind")" "$bytes"

echo "== A folder at the place, and a link to one"
takes_away
mkdir "$place" "$work/folder"
echo kept > "$place/kept"
echo kept > "$work/folder/kept"
fails_to_install "$package"
is "the folder at the place" "$(ls -A "$place")" kept
rm -r "$place"
ln -s "$work/folder" "$place"
fails_to_install "$package"
is "the link at the place" "$(readlink "$place")" "$work/folder"
is "the folder of the link" "$(ls -A "$work/folder")" kept
if [ -e "$place_of_the_notices" ]; then
  echo "an installation that failed left the notices" >&2
  exit 1
fi
rm "$place"

echo "== A link to a folder"
sudo mv /usr/local/bin /usr/local/bin.aside
mkdir "$work/tools"
echo other > "$work/tools/other"
sudo ln -s "$work/tools" /usr/local/bin
installs "$package"
holds_the_released_program
is "the link in the place of the folder" "$(readlink /usr/local/bin)" "$work/tools"
is "the folder of the link" "$(ls -A "$work/tools")" $'hivemind\nother'
is "the other file" "$(cat "$work/tools/other")" other
sudo rm /usr/local/bin
sudo mv /usr/local/bin.aside /usr/local/bin
takes_away
