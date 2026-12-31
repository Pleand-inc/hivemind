# updating-the-program

## Purpose

States how a person brings the installed `hivemind` to another version with the command `hivemind update`: which version it takes, what it asks of the network, what it says and what it refuses. It also states what `README.md` says of it.

The install script, the place of the program, the folder of a version, the version in use and when a version is whole are those of the spec `installing-the-program`, which states what an installation does. The addresses of a release are those of the spec `releases`.

In the scenarios the computer runs Linux on x86-64, `0.5.0` is in use and is the program that is called, the latest release is `0.7.0`, and the releases `0.5.0`, `0.6.0` and `0.7.0` are there, unless a scenario says otherwise.

## ADDED Requirements

### Requirement: `hivemind update` installs the newest release

Without a word after it the command downloads `install.sh` from `releases/latest/download` and runs it. It installs in no other way, so each requirement of the spec `installing-the-program` on the install script holds for it. It writes the script into no file.

#### Scenario: What the command does by itself

- **WHEN** the `install.sh` of the latest release holds one line that prints `ran`, and `hivemind update` runs
- **THEN** it ends with 0, its standard output is `ran`, `~/.local` holds what it held, as it was, and neither the folder for temporary files nor the folder in which the command was given holds a new file

#### Scenario: A newer release is there

- **WHEN** `hivemind update` runs
- **THEN** it ends with 0, `hivemind --version` at the place prints `hivemind 0.7.0`, and the folder of `0.5.0` is there

#### Scenario: The newest release is in use

- **WHEN** `0.7.0` is in use, and `hivemind update` runs
- **THEN** it ends with 0, its standard output says that `0.7.0` is in use already, the one download was that of `install.sh`, and `~/.local` holds what it held, as it was

#### Scenario: A build in another folder

- **WHEN** `/opt/hivemind-build/hivemind update` runs on a computer without an installed `hivemind`
- **THEN** it ends with 0, `0.7.0` is in use at the place, and `/opt/hivemind-build/hivemind` has the bytes that it had

### Requirement: `hivemind update <version>` installs that release

When no folder of the version is on the computer, the command downloads `install.sh` from `releases/download/v<version>` and runs it, whether the version is higher or lower than the one in use.

#### Scenario: A release that is not on the computer

- **WHEN** `hivemind update 0.6.0` runs, and in another case `0.7.0` is in use and alone on the computer
- **THEN** it ends with 0, `hivemind --version` at the place prints `hivemind 0.6.0`, and nothing was downloaded from `releases/latest`

### Requirement: For a version on the computer `hivemind update <version>` runs the script that it carries

When the folder of the version is on the computer, the command downloads no `install.sh`. It runs the install script that it carries, which is that of its own release with the asked version in the place of its own. That script downloads nothing when the version is whole, and the archive of the version when it is not.

#### Scenario: The way back without a network

- **WHEN** `0.5.0` and `0.6.0` are installed, `0.6.0` is in use, and `hivemind update 0.5.0` runs while each download fails
- **THEN** it ends with 0, no download was tried, `hivemind --version` at the place prints `hivemind 0.5.0`, and the folder of `0.6.0` is there

#### Scenario: The version in use

- **WHEN** `hivemind update 0.5.0` runs while each download fails
- **THEN** it ends with 0, its standard output says that `0.5.0` is in use already, and no download was tried

#### Scenario: A damaged version

- **WHEN** `0.5.0` and `0.6.0` are installed, the program of `0.6.0` is deleted from its folder, `0.5.0` is in use, and `hivemind update 0.6.0` runs
- **THEN** it ends with 0, `hivemind --version` at the place prints `hivemind 0.6.0`, and what was downloaded is the archive and `SHA256SUMS` of `0.6.0` alone

### Requirement: `hivemind update` tells what the installation tells

What the install script writes to its standard output and to its standard error goes to those of the command. The command ends with 0 when the script did, and otherwise with 1.

#### Scenario: An installation that succeeds and one that fails

- **WHEN** `hivemind update` runs, and in another case the archive of `0.7.0` has another byte than the released one
- **THEN** in the first case it ends with 0 and its standard output holds `0.7.0`, the full path of the place and `hivemind update 0.5.0`, and in the second it ends with 1, its standard error says that the checksum differs, and `0.5.0` is in use

### Requirement: `hivemind update` runs no install script that did not arrive whole

When the download of `install.sh` fails, the command runs nothing of it, changes nothing, says that the download failed with the address of the file, and ends with 1.

#### Scenario: A script that does not arrive

- **WHEN** the download of `install.sh` is answered with 404, in another case breaks off after some of its lines arrived, and in a third no `curl` is in `PATH`, and `hivemind update` runs
- **THEN** each time it ends with 1, its standard error says that the download failed and holds the address of `install.sh`, no line of the script ran, and `~/.local` holds what it held, as it was

### Requirement: `hivemind update` takes a version and nothing else

A version is three numbers with dots between them. For another word, and for more than one word, the command downloads nothing, changes nothing, says in its standard error that it takes one version of three numbers with dots between them, and ends with 2.

#### Scenario: Words that are no version

- **WHEN** `hivemind update` runs with `v0.6.0`, `latest`, `0.6`, `0.6.0-rc.1`, `../0.6.0` and an empty text, and with the two words `0.6.0` and `0.7.0`, each in a case of its own
- **THEN** each ends with 2, its standard error says what the command takes, nothing was downloaded, and `~/.local` holds what it held, as it was

#### Scenario: Numbers of more than one digit

- **WHEN** the release `10.20.300` is there, and `hivemind update 10.20.300` runs
- **THEN** it ends with 0, and `hivemind --version` at the place prints `hivemind 10.20.300`

### Requirement: On a Mac `hivemind update` refuses a release without an archive for macOS

The releases up to `0.4.0` have none. For such a version the command on macOS downloads nothing, changes nothing, says that the releases up to `0.4.0` have no file for macOS that it can install, and ends with 1. On Linux it installs them as their own install script does, with the program as a file at the place.

#### Scenario: A release with the package alone

- **WHEN** `hivemind update 0.4.0` runs on macOS, in another case `hivemind update 0.3.12`, and in a third `hivemind update 0.10.0` for a release that is there
- **THEN** the first two end with 1, their standard error names the asked version, `0.4.0` and macOS, nothing was downloaded, and `~/.local` holds what it held, as it was, and the third ends with 0

#### Scenario: Such a release on Linux

- **WHEN** the `install.sh` of `0.4.0` puts its program as a file at the place, and `hivemind update 0.4.0` runs on Linux
- **THEN** it ends with 0, the place is a file, and `hivemind --version` there prints `hivemind 0.4.0`

### Requirement: Nothing but `hivemind update` looks for a version

No other command and no process of `hivemind` asks whether a newer version is there, installs one, or says that there is one.

#### Scenario: The other commands while a newer release is there

- **WHEN** `hivemind hook run` starts the companion of a session, the companion makes two rounds, and `hivemind hook show`, `hivemind work list` and `hivemind session list` run
- **THEN** nothing was asked of `github.com`, no output holds `0.7.0` or `hivemind update`, and `0.5.0` is in use

#### Scenario: Which part of the program knows the releases

- **WHEN** the code of the program is read
- **THEN** the one file that holds the address of the releases, or that starts the install script, is that of `hivemind update`, and the one call of it is that of this command

### Requirement: The readme says how another version is installed

The section "Installing" gives `hivemind update` for the newest release and `hivemind update <version>` for one version, also an older one. It says that the version before stays on the computer and is put in use again without a download, that nothing looks for a new version by itself, that a companion and a watcher which run go on with the version that they began with, and that `hivemind update` cannot install a release up to `0.4.0` on a Mac. The table of the commands names `hivemind update`.

#### Scenario: The words on the update

- **WHEN** `README.md` is read
- **THEN** the section holds each of the statements that the requirement names, and the table of the commands has a line for `hivemind update`
