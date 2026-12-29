# Release the program with installers

## Why

`hivemind` has no release. A person who wants it on a computer clones the repository, installs Rust, builds the program and chooses a folder for it, and does all of it again for each new version. The hook in the settings of Claude Code names the program by its path, so a build that lands in another folder leaves the hook at the old one.

## What Changes

- **A push to `main` starts a release under the version of `Cargo.toml`.** A workflow builds the program for macOS and for Linux, each for two processors, tries it there, and publishes the files as the newest release. One release is made at a time.
- **A pull request into `main` whose version is not higher than each released one fails its check**, so a forgotten version is found before the merge. So does any pull request that brings a library without a text of its licence.
- **macOS gets a package**, `hivemind-macos.pkg`, which puts one program for Apple silicon and Intel at `/usr/local/bin/hivemind`.
- **Linux gets an archive for each processor and the script `install.sh`**, which takes the archive of the computer, compares it with its checksum, and puts the program at `~/.local/bin/hivemind`.
- **An update is the same installation again.** The program stays at its place, so the hook goes on naming it. An older release is installed over a newer one in the same way.
- **`https://github.com/Pleand-inc/hivemind/releases/latest/download/<name>` gives the newest file.** The package and the archives are uploaded a second time under a name without the version for it.
- **The licence texts of the libraries in the program go with it**: one file, `THIRD-PARTY-NOTICES.txt`, in the release, in each archive and in the package, which an installation puts on the computer.
- **The README says how the program is installed on each system**, what macOS does with a package that a browser downloaded, how the package is opened then, how a hook that names an earlier build comes to name the installed program, and how the program is taken away.

## What it costs

- The files carry no signature of Apple and are not notarized. macOS blocks a package that a browser downloaded until the person allows it in the System Settings. The lines of the README download with `curl`, which sets no mark that macOS blocks.
- A change that is to be released raises the version, in `Cargo.toml` and in `Cargo.lock`. A pull request into `main` that forgot it fails.
- When two more pushes to `main` come while a release is made, the version of the first of the two is not released. The release of the second holds its changes.
- The program for macOS needs macOS 11.0 or a newer one. On an older one the package says so and installs nothing.
- The programs for Linux need the C library of Ubuntu 24.04 or a newer one. On an older system the install script says so and installs nothing, and the person builds the program there.
- The checksums show a download that broke. They stand beside the files, so they do not show a release that somebody exchanged.
- A release is public, and a copy that somebody took of it stays.

## What speaks against it

- Whoever uses `hivemind` works with Claude Code and could build the program. The building needs Rust and a compiler of C, and it is needed again on each computer and for each version.

## Not in this change

- a signature of Apple and the notarization
- a program for Windows, since `hivemind` is for unix alone
- a command that updates the program, or one that looks for a new version
- a package of Homebrew, of a Linux distribution, of npm or of crates.io
- a program for Linux that needs no C library of the system
- a run of the tests in the release: they ran for the pull request that brought the commit

## Capabilities

### New Capabilities

- `releases`: when a version is released, what makes a version new, which files a release holds, and at which addresses they are.
- `installing-the-program`: what the package for macOS and the install script for Linux put on a computer, what they refuse, what an update does, and what the README says of it.

### Modified Capabilities

- none

## Impact

- `.github/workflows/release.yml` is new, and so is `.github/workflows/installers.yml`, which makes and tries the files of a release for a pull request that changes how they are made, and releases nothing. `.github/workflows/checks.yml` gets the job `version`, a step that writes the notices of the libraries, the two new groups of tests in `TESTS_1`, and the runner `ubuntu-24.04-arm` in its check of workflows.
- `release/` is new: `install.sh`, `macos/build-pkg.sh`, `macos/try-pkg.sh`, `macos/postinstall`, `macos/distribution.xml`, the script that writes the notices of the libraries, and `licences/` with the texts of the libraries that carry none.
- `crates/hivemind/tests/specs`: tests of the two specs. No code of the program changes.
- `README.md`: a section "Installing" before "Setting a computer up", whose first sentence points to it, and a section on how a release comes out.
- No secret and no setting of the repository on GitHub changes.
