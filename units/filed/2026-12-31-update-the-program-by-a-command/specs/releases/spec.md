# releases

## MODIFIED Requirements

### Requirement: A release is made only when each of its programs was built and tried

The workflow of the release publishes nothing when the version is not new, when a program cannot be built, or when what was built fails where it is tried. Each archive is installed by the `install.sh` of the release into a home folder made for it, on the system that it is for, and the installed program is started there: on Linux with the processor of the archive, and on macOS as a program of arm64 and as one of x86-64.

#### Scenario: Where each program is tried

- **WHEN** the jobs of the workflow of the release are read
- **THEN** each of the two jobs for Linux installs its archive with `install.sh` on its runner, whose processor is that of the archive, and starts the installed program, the job for macOS installs its archive with `install.sh` and starts the installed program as one of arm64 and as one of x86-64, and the job that publishes needs these three jobs

#### Scenario: What the publishing waits for

- **WHEN** the jobs of the workflow of the release are read
- **THEN** the job that writes the notices of the libraries needs the job that looks at the version, each job that builds needs both, the job that publishes needs each of these jobs, and no other job may write to the repository
- **AND** none of those jobs and no step of them holds a condition or `continue-on-error`, so a step that fails ends the run before a release is made

#### Scenario: A build that fails for one system

- **WHEN** the build for one of the systems fails
- **THEN** no release and no tag of that version is there

### Requirement: A release holds the files for macOS and for Linux

A release holds these nine files, and no file for Windows. In a name, `<version>` is the version of the release.

| What it is for | With the version | Without it |
| --- | --- | --- |
| macOS, on Apple silicon and Intel | `hivemind-<version>-macos.tar.gz` | `hivemind-macos.tar.gz` |
| Linux on x86-64 | `hivemind-<version>-linux-amd64.tar.gz` | `hivemind-linux-amd64.tar.gz` |
| Linux on arm64 | `hivemind-<version>-linux-arm64.tar.gz` | `hivemind-linux-arm64.tar.gz` |
| The installation on macOS and Linux | | `install.sh` |
| The notices of the libraries, for each system | | `THIRD-PARTY-NOTICES.txt` |
| The checksums | | `SHA256SUMS` |

The two files of a line hold the same bytes. An archive holds two files: the program `hivemind` for the system and the processors that the name of the archive tells, which can be executed, and `THIRD-PARTY-NOTICES.txt` with the bytes of the one of the release.

#### Scenario: The files of a release

- **WHEN** the files of a release are listed
- **THEN** they are those nine and no other

#### Scenario: The two names of a file

- **WHEN** the archives of a release are downloaded under both names
- **THEN** the two files of each line have the same bytes

#### Scenario: What an archive holds

- **WHEN** each of the three archives is unpacked
- **THEN** it gives two files, `hivemind`, which can be executed and is a program for macOS where the name of the archive holds `macos`, for Linux on x86-64 where it holds `amd64` and for Linux on arm64 where it holds `arm64`, and `THIRD-PARTY-NOTICES.txt`, which has the bytes of the one of the release

### Requirement: The programs of a release are built from the lock file and tell its version

Each program is built with `cargo build --release --locked` by the release of Rust that `RUST_RELEASE` of the workflow of pull requests names. The programs for Linux are built on the runners `ubuntu-24.04` and `ubuntu-24.04-arm`, by these names, so that they need no newer C library than that of Ubuntu 24.04. `hivemind --version` of each prints `hivemind` and the version of the release.

#### Scenario: The build of each program

- **WHEN** the jobs of the workflow of the release that build are read
- **THEN** each puts the release of Rust on its runner that `RUST_RELEASE` of the workflow of pull requests names, and builds each program with `cargo build --release --locked`, and the runner is `ubuntu-24.04` for the program for Linux on x86-64 and `ubuntu-24.04-arm` for the one on arm64

#### Scenario: The version of each program

- **WHEN** the program of the archive for macOS runs there with `--version` as a program of arm64 and as one of x86-64, and the program of each archive for Linux runs on Linux with its processor
- **THEN** each of the four runs ends with 0 and prints the line `hivemind <version>` with the version of the release

### Requirement: The newest release is found at addresses that stay the same

`https://github.com/Pleand-inc/hivemind/releases/latest/download/<name>` gives the file of the latest release, for each name without a version. `https://github.com/Pleand-inc/hivemind/releases/download/v<version>/<name>` gives the file of that release, also after a newer one came out.

#### Scenario: A newer release came out

- **WHEN** a release `0.5.0` and then a release `0.6.0` came out, and `hivemind-macos.tar.gz`, `hivemind-linux-amd64.tar.gz`, `hivemind-linux-arm64.tar.gz`, `install.sh`, `THIRD-PARTY-NOTICES.txt` and `SHA256SUMS` are downloaded from `releases/latest/download`
- **THEN** each has the bytes of the file of that name of the release `0.6.0`, and the program of each archive prints `hivemind 0.6.0`

#### Scenario: The files of an earlier release

- **WHEN** the same two releases came out, and the same six names and `hivemind-0.5.0-macos.tar.gz`, `hivemind-0.5.0-linux-amd64.tar.gz` and `hivemind-0.5.0-linux-arm64.tar.gz` are downloaded from `releases/download/v0.5.0`
- **THEN** each has the bytes of the file of that name of the release `0.5.0`, and the program of each archive prints `hivemind 0.5.0`

## ADDED Requirements

### Requirement: The program for macOS is one file for both processors

The program in the archive for macOS runs on Apple silicon and on Intel without a translation.

#### Scenario: Both processors

- **WHEN** `lipo -archs` runs for the program of the archive for macOS
- **THEN** it prints `x86_64` and `arm64`

### Requirement: The program for macOS is built for macOS 11.0

Both halves of the program are built for macOS 11.0 as the oldest one, which is the oldest that the release of Rust in `RUST_RELEASE` of the workflow of pull requests builds for on Apple silicon.

#### Scenario: The oldest macOS of each half

- **WHEN** `vtool -show-build` runs for each of the two halves of the program of a release
- **THEN** both name `11.0` as `minos`
