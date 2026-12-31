# releases

## Purpose

States when a version of `hivemind` is released, what makes a version new, which files a release holds, and at which addresses a person finds them. What the files do on a computer is in the spec `installing-the-program`.

The version is the one of the workspace in `Cargo.toml`. The workflow of the release is `.github/workflows/release.yml`, and the workflow of pull requests is `.github/workflows/checks.yml`.

## Requirements

### Requirement: A commit that reaches `main` is released under its version

A push to `main` starts the workflow of the release, and nothing else starts it. A run of it that goes to its end publishes one release, as the latest one, whose tag is `v` and the version, at the pushed commit. The tag is made with the release and not before it.

#### Scenario: A push to `main` with a new version

- **WHEN** a commit whose version is new is pushed to `main`, and the run that it starts goes to its end
- **THEN** one release more than before is there, it is the latest one, its tag is `v` and that version, and the tag names that commit

#### Scenario: What starts the workflow

- **WHEN** the workflow of the release is read
- **THEN** its one event is a push, the one branch of that event is `main`, and the event names no path, so a push that changes any file starts it

#### Scenario: What makes the tag

- **WHEN** the steps of the workflow of the release are read
- **THEN** the one step that writes to the repository is the one that publishes the release with its files, and it names the pushed commit as the target and the release as the latest one

### Requirement: Only a new version is released

A version is new when it is three numbers with dots between them and is higher than the version of each tag that is `v` and three such numbers. A tag of another form, such as `vendor-1`, is not counted. The workflow of the release looks at that before it builds. For a version that is not new it fails, names the version, and changes no release and no tag.

#### Scenario: A version that is new

- **WHEN** the step that looks at the version runs with the version `0.10.0`, once where no tag is there and once where the tags are `v0.2.0` and `v0.9.1`
- **THEN** it ends with 0 both times

#### Scenario: A version that is not new

- **WHEN** the step runs where the tags are `v0.2.0` and `v0.9.1`, with each of the versions `0.9.1`, `0.2.0`, `0.3.0` and `1.0.0-rc.1`
- **THEN** each run ends with a status other than 0 and names the version, and it made, moved or deleted no tag and no release

#### Scenario: A tag of another form

- **WHEN** the step runs with the version `0.10.0` where the tags are `v0.9.1`, `vendor-1`, `v2` and `v1.0.0-rc.1`
- **THEN** it ends with 0

#### Scenario: Tags that cannot be read

- **WHEN** the step runs where the remote of the repository does not answer
- **THEN** it ends with a status other than 0

#### Scenario: What waits for the look at the version

- **WHEN** the jobs of the workflow of the release are read
- **THEN** each job that builds a program needs the job that looks at the version

### Requirement: One release is made at a time

All runs of the workflow of the release are of one group of concurrency, so that two of them do not go on at the same time, and a run that goes on is not cancelled.

#### Scenario: A push while a release is built

- **WHEN** the workflow of the release is read
- **THEN** all its runs are of one group of concurrency, and a run that goes on is not cancelled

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

### Requirement: A pull request into `main` brings a new version

The job `version` of the workflow of pull requests runs the step that looks at the version for a pull request into `main`, and fails when the step fails. For a pull request into another branch it does not run. It looks when the workflow runs: a pull request whose base is changed to `main` is looked at when it gets its next commit.

#### Scenario: The step of the check

- **WHEN** the two workflows are read
- **THEN** the job `version` holds the step with the same commands as the workflow of the release, under the one condition that the base of the pull request is `main`, and without `continue-on-error`

#### Scenario: What starts the check

- **WHEN** the event of the workflow of pull requests is read
- **THEN** it is `pull_request` and names no type, no branch and no path, so the opening of a pull request and each commit to it start a run, and a change of its base starts none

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

### Requirement: The notices name each library in the program with its licence

`THIRD-PARTY-NOTICES.txt` holds each library that the program links on macOS or on Linux, the standard library of Rust among them. For each it names the version, the systems whose program holds it and the licence, and gives the whole text of each file of a licence or of a notice that the library carries. For a library that carries no such file it gives the text that the repository keeps for that library and that version. A library that a test or the build alone uses, such as one that writes code while the program is built, is not in it.

#### Scenario: The libraries of each system

- **WHEN** the file is written, and the libraries that `cargo tree` names as linked into `hivemind` are read for each of the four programs of a release
- **THEN** the file holds each of them and the standard library of Rust, with the version, the licence, the whole texts, and `macOS`, `Linux` or both as the systems whose programs hold it

#### Scenario: A library that a test or the build alone uses

- **WHEN** the file is written while `rcgen` is a dependency of the tests alone and `serde_derive` runs in the build alone
- **THEN** the file names neither of the two

#### Scenario: A library that carries no text

- **WHEN** the file is written while the program for macOS holds `objc2-core-foundation`, whose package holds no file of a licence, and the repository keeps a text for its version
- **THEN** the file holds `objc2-core-foundation` with its version, its licence and that text

### Requirement: A library without a text of its licence holds the release back

When a library of the program carries no file of a licence and the repository keeps no text for that library and that version, the notices are not written, and no release is made.

#### Scenario: A text of another version

- **WHEN** a library of the program carries no file of a licence, the repository keeps a text for another version of it alone, and the notices are to be written, and in another case it keeps none at all
- **THEN** the command ends with a status other than 0, names the library with its version, and leaves no `THIRD-PARTY-NOTICES.txt`

#### Scenario: What waits for the notices

- **WHEN** the jobs of the workflow of the release are read
- **THEN** the job that publishes needs the job that writes the notices, and that job writes them with this command

### Requirement: A pull request shows a library without a text of its licence

The workflow of pull requests writes the notices of the libraries for each pull request, and fails when the command fails.

#### Scenario: The step that writes the notices

- **WHEN** the two workflows are read
- **THEN** a job of the workflow of pull requests holds a step with the command by which the workflow of the release writes the notices, under no condition on the pull request, and without `continue-on-error`

### Requirement: The programs of a release are built from the lock file and tell its version

Each program is built with `cargo build --release --locked` by the release of Rust that `RUST_RELEASE` of the workflow of pull requests names. The programs for Linux are built on the runners `ubuntu-24.04` and `ubuntu-24.04-arm`, by these names, so that they need no newer C library than that of Ubuntu 24.04. `hivemind --version` of each prints `hivemind` and the version of the release.

#### Scenario: The build of each program

- **WHEN** the jobs of the workflow of the release that build are read
- **THEN** each puts the release of Rust on its runner that `RUST_RELEASE` of the workflow of pull requests names, and builds each program with `cargo build --release --locked`, and the runner is `ubuntu-24.04` for the program for Linux on x86-64 and `ubuntu-24.04-arm` for the one on arm64

#### Scenario: The version of each program

- **WHEN** the program of the archive for macOS runs there with `--version` as a program of arm64 and as one of x86-64, and the program of each archive for Linux runs on Linux with its processor
- **THEN** each of the four runs ends with 0 and prints the line `hivemind <version>` with the version of the release

### Requirement: `SHA256SUMS` tells the checksum of each other file

`SHA256SUMS` holds one line for each of the eight other files of the release, in the form that `shasum --algorithm 256 --check` reads.

#### Scenario: The files as they were released

- **WHEN** the nine files of a release are downloaded into one folder and `shasum --algorithm 256 --check SHA256SUMS` runs there
- **THEN** it ends with 0 and names the eight other files

#### Scenario: A file with another byte

- **WHEN** one byte of one of the eight files is changed and the same command runs
- **THEN** it ends with a status other than 0 and names that file

### Requirement: The newest release is found at addresses that stay the same

`https://github.com/Pleand-inc/hivemind/releases/latest/download/<name>` gives the file of the latest release, for each name without a version. `https://github.com/Pleand-inc/hivemind/releases/download/v<version>/<name>` gives the file of that release, also after a newer one came out.

#### Scenario: A newer release came out

- **WHEN** a release `0.5.0` and then a release `0.6.0` came out, and `hivemind-macos.tar.gz`, `hivemind-linux-amd64.tar.gz`, `hivemind-linux-arm64.tar.gz`, `install.sh`, `THIRD-PARTY-NOTICES.txt` and `SHA256SUMS` are downloaded from `releases/latest/download`
- **THEN** each has the bytes of the file of that name of the release `0.6.0`, and the program of each archive prints `hivemind 0.6.0`

#### Scenario: The files of an earlier release

- **WHEN** the same two releases came out, and the same six names and `hivemind-0.5.0-macos.tar.gz`, `hivemind-0.5.0-linux-amd64.tar.gz` and `hivemind-0.5.0-linux-arm64.tar.gz` are downloaded from `releases/download/v0.5.0`
- **THEN** each has the bytes of the file of that name of the release `0.5.0`, and the program of each archive prints `hivemind 0.5.0`

### Requirement: A release needs no secret of the repository

The workflow of the release reads no secret but the token that GitHub gives each run. It signs nothing with an identity of Apple and asks Apple for no notarization.

#### Scenario: What the workflow reads

- **WHEN** the workflow of the release and the files of `release/` are read
- **THEN** none of them names a secret of the repository or of an environment, and none calls `notarytool` or names an identity for a signature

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
