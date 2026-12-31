# Update the program by a command

## Why

Each new version of `hivemind` is installed like the first one. On a Mac a person downloads a package, and the installer asks for the password of an administrator each time, for a program that one person uses. On Linux the person looks the lines of the README up again. On both the earlier program is gone after it, so the way back from a version with a fault is one more download.

## What Changes

- **`hivemind update` brings the newest release, and `hivemind update <version>` one version, also an older one.** No window opens and no password is asked for.
- **A Mac is installed with the lines that Linux has**: they save `install.sh` and start it. One script installs on both systems, and `hivemind update` runs that script.
- **Each version has a folder of its own in `~/.local/share/hivemind/versions`**, and `~/.local/bin/hivemind` is a link to the program of one of them. The hook names the link, so it stands over each update.
- **The version that was in use before stays on the computer.** `hivemind update <version>` puts it in use again without a download. Older ones are deleted.
- **BREAKING: the package for macOS goes.** A release holds `hivemind-macos.tar.gz` in its place, one program for both processors.
- **A Mac that has the package is told how to leave it**: the script gives the line that makes the hook name the new program, and the one that deletes the old one.
- **Nothing looks for a new version by itself.** Only a person who gives `hivemind update` hears of one.

## What it costs

- A person with the package installs once more with the lines of the README, gives `hivemind hook add` again, and deletes the old program with a password. `hivemind` of `0.4.0` has no `update`.
- `~/.local/bin` is not in the `PATH` of a new Mac, as `/usr/local/bin` is. The script gives the line that puts it there and changes no file of the shell.
- The first installation with this layout over a release up to `0.4.0` leaves no version to go back to on the computer: the earlier program is a file at the place and gives way to the link. On Linux `hivemind update 0.4.0` brings it back with a download.
- Two versions lie on the computer. The program for macOS of `0.4.0` has 14 MB.
- `hivemind update 0.4.0` does not work on a Mac, because that release and those before it have no archive for macOS. The command says so. On Linux it works and brings the layout of that release back, which has no `hivemind update`: the lines of the README lead forward again.
- A checksum shows a download that broke, and not a release that somebody replaced. It stands beside the files. That holds today too, and `hivemind update` makes it one word to run what the release holds.
- A person learns of a new version only where they look for one.
- A companion and a watcher that run go on with the version that they began with, as today.

## What speaks against it

- The lines of the README already bring a newer version on Linux, and the package does on a Mac. What the command adds there is that nobody has to look the lines up, that a Mac asks for no password, and the way back.

## Not in this change

- an update that runs by itself, and a notice that a newer version is there
- a signature of Apple, the notarization, and a signature of our own for a release
- a command that lists or deletes the versions on the computer
- the deletion of the program that a package put on a Mac, which needs the rights of an administrator
- a program for Windows

## Capabilities

### New Capabilities

- `updating-the-program`: the command `hivemind update`, what it takes, says and refuses.

### Modified Capabilities

- `installing-the-program`: one script for macOS and Linux, a folder for each version, the link at the place, which versions stay, two installations at the same time, and what a Mac with the package is told. What the package did goes.
- `releases`: an archive for macOS in the place of the package.

## Impact

- `release/install.sh`: macOS, the folders of the versions, the link, the version before, the mark of a running installation. `release/macos/` loses the package and its trial, and gets the script that makes the archive.
- `.github/workflows/release.yml` and `installers.yml`: the job for macOS makes, unpacks and starts an archive. `checks.yml`: the new group of tests in `TESTS_1`.
- `crates/hivemind`: the command `update`, in a module of its own, with one entry in `command_line.rs` and one in `main.rs`. The program carries the text of `release/install.sh`.
- `crates/hivemind/tests/specs`: the tests of the package go, and those of the script run for both systems.
- `README.md`: the section "Installing" and the table of the commands.
- No secret and no setting of the repository on GitHub changes.
