# installing-the-program

## Purpose

States what the files of a release do on a computer: the package for macOS and the install script for Linux, what each of them puts where, what it refuses, and what an installation over an earlier one does. It also states what `README.md` says of it.

The package is `hivemind-macos.pkg`, and the install script is `install.sh`, both of a release as the spec `releases` states it. The place of the program is `/usr/local/bin/hivemind` on macOS and `~/.local/bin/hivemind` on Linux. The place of the notices, the file `THIRD-PARTY-NOTICES.txt` of the release, is the folder `/usr/local/share/doc/hivemind` on macOS and `~/.local/share/doc/hivemind` on Linux. In the scenarios on the install script the computer runs Linux on x86-64 and holds no `hivemind`, and `~/.local/bin` is in `PATH`, unless a scenario says otherwise.

## Requirements

### Requirement: The package puts one program for both processors at `/usr/local/bin/hivemind`

The program runs on Apple silicon and on Intel without a translation. It belongs to root, each user can run it, and no other user can write it. It carries no mark of a download, also when the package carries one. The package makes the folder `/usr/local/bin` when it is not there.

#### Scenario: A Mac without the folder

- **WHEN** the package is installed on a Mac without `/usr/local/bin`
- **THEN** the folder is there, belongs to root and has the mode 755, and `/usr/local/bin/hivemind` belongs to root and has the mode 755

#### Scenario: Both processors

- **WHEN** the package was installed, and `lipo -archs /usr/local/bin/hivemind` runs
- **THEN** it prints `x86_64` and `arm64`

#### Scenario: A package that a browser downloaded

- **WHEN** the package carries the attribute `com.apple.quarantine` and is installed with `sudo installer -pkg hivemind-macos.pkg -target /`
- **THEN** the command ends with 0, `/usr/local/bin/hivemind` carries no `com.apple.quarantine`, and `hivemind --version` ends with 0

#### Scenario: A Mac with Apple silicon and without Rosetta

- **WHEN** the file `Distribution` of the package is read
- **THEN** its `hostArchitectures` names `arm64` and `x86_64`, so that the installation asks for no Rosetta

### Requirement: The package refuses a macOS older than 11.0

Both halves of the program are built for macOS 11.0 as the oldest one, which is the oldest that the release of Rust in `RUST_RELEASE` of the workflow of pull requests builds for on Apple silicon. On an older macOS the package installs nothing and says that `hivemind` needs macOS 11.0 or a newer one.

#### Scenario: The oldest macOS of each half

- **WHEN** `vtool -show-build` runs for each of the two halves of the program of a release
- **THEN** both name `11.0` as `minos`

#### Scenario: An older macOS

- **WHEN** the check of the installation in the file `Distribution` of the package runs for macOS 10.15.7, and in two more cases for 11.0 and 26.0
- **THEN** it refuses the installation in the first case with a message that says that `hivemind` needs macOS 11.0 or a newer one, and lets it go on in the two others

### Requirement: The package leaves the folders and the other files in them as they are

When `/usr/local`, `/usr/local/bin`, `/usr/local/share` or `/usr/local/share/doc` is there, the package changes neither its owner nor its mode, and no file of others in it. When a link to a folder stands in the place of one of them, the link stays, and what the package puts there goes into the folder that the link names.

#### Scenario: A folder of a user

- **WHEN** the four folders belong to a user, have the mode 775 and hold each the file `other` of that user, and the package is installed
- **THEN** each folder belongs to that user and has the mode 775, and each `other` has the owner, the mode and the bytes that it had

#### Scenario: A link to a folder

- **WHEN** `/usr/local/bin` is a link to the folder `/opt/tools/bin`, which holds the file `other`, and the package is installed
- **THEN** `/usr/local/bin` is still that link, and `/opt/tools/bin` holds the program `hivemind` and `other` with the bytes that it had

### Requirement: An installation puts the notices of the libraries on the computer

The package and the install script each put `THIRD-PARTY-NOTICES.txt` of their release at the place of the notices, with the mode 644, and make the folders on the way that are not there. The one of the package belongs to root. An installation over an earlier one replaces the file.

#### Scenario: The notices on macOS

- **WHEN** the package is installed on a Mac without `/usr/local/share`
- **THEN** `/usr/local/share/doc/hivemind` holds `THIRD-PARTY-NOTICES.txt` alone, which belongs to root, has the mode 644 and has the bytes of the one of the release, and each folder on the way that was made belongs to root and has the mode 755

#### Scenario: The notices on Linux

- **WHEN** `~/.local` does not exist, the umask is 077, and `sh install.sh` runs
- **THEN** `~/.local/share/doc/hivemind` holds `THIRD-PARTY-NOTICES.txt` alone, which has the mode 644 and the bytes of the one of the release

#### Scenario: The notices of an earlier version

- **WHEN** the version `0.1.0` is installed, the notices of `0.2.0` differ from its own, and the package of `0.2.0` is installed, and in another case the `install.sh` of `0.2.0` runs on Linux
- **THEN** the file at the place of the notices has the bytes of the one of `0.2.0`

### Requirement: Both halves of the program for macOS carry a signature without an identity

Each half has a signature that is made ad hoc and names nobody.

#### Scenario: The signature of each half

- **WHEN** `codesign --verify --strict --all-architectures` runs for the program of the package, and `codesign -dv` for each of its two halves
- **THEN** the first ends with 0, and the others name the signature `adhoc` and no team

### Requirement: The install script puts the program of the computer at `~/.local/bin/hivemind`

On Linux the script downloads the archive for the processor of the computer and puts its program at the place, with the mode 755. It makes the folders on the way that are not there. It asks for no rights of an administrator.

#### Scenario: Each processor

- **WHEN** `sh install.sh` runs on a computer whose `uname -m` is `x86_64`, and in two more cases `aarch64` and `arm64`
- **THEN** it ends with 0, and `~/.local/bin/hivemind` has the mode 755 and the bytes of the program of `hivemind-linux-amd64.tar.gz` in the first case and of `hivemind-linux-arm64.tar.gz` in the two others

#### Scenario: A home folder without `.local`

- **WHEN** `~/.local` does not exist, the umask is 077, and `sh install.sh` runs
- **THEN** it ends with 0, and `~/.local/bin/hivemind` has the mode 755

#### Scenario: No rights of an administrator

- **WHEN** `sh install.sh` runs as a user who is not root and for whom each call of `sudo` fails, and the text of the script is read
- **THEN** it ends with 0, the program is at its place, and the text does not name `sudo`

### Requirement: The install script of a release installs that release

The script takes the archive and the checksums of the release that it belongs to, also when a newer one is there.

#### Scenario: A newer release is there

- **WHEN** the latest release is `0.2.0`, and the `install.sh` of the release `0.1.0` runs
- **THEN** `~/.local/bin/hivemind --version` prints `hivemind 0.1.0`, and nothing was downloaded from `releases/latest`

#### Scenario: The script in a release

- **WHEN** the step that writes the `install.sh` of a release runs for the version `0.1.0`
- **THEN** the script that it writes names the version `0.1.0`, and differs from `release/install.sh` in that version alone

### Requirement: The install script refuses a computer without a program

On another system than Linux, and on another processor than x86-64 and arm64, the script downloads nothing, changes nothing and ends with a status other than 0. It names what it found. On macOS it names the package.

#### Scenario: macOS

- **WHEN** `sh install.sh` runs on macOS
- **THEN** it ends with a status other than 0, its standard error names macOS and `hivemind-macos.pkg`, nothing was downloaded, and `~/.local` is as it was

#### Scenario: Another system and another processor

- **WHEN** `uname -s` is `FreeBSD`, and in another case `uname -m` is `riscv64`, and `sh install.sh` runs
- **THEN** it ends with a status other than 0, its standard error holds `FreeBSD` or `riscv64`, nothing was downloaded, and `~/.local` is as it was

### Requirement: The install script puts no program in place that it did not check

Before the script puts the program at its place, it compares the archive with its line in `SHA256SUMS` and starts the unpacked program once with `--version`. It unpacks and starts the program in a folder beside the place of the program, and not in the folder for temporary files, which can forbid to start programs. When a download fails, when the archive differs from its checksum or has no line there, when the archive cannot be unpacked or lacks one of its two files, when the program does not start or prints another version than that of the script, and when the folder of the program or that of the notices cannot be made or written, it ends with a status other than 0 and says which of these it met. Of a program that does not start it prints what the start printed, and it names the C library when the start named it, and in no other case. An earlier program and its notices stay as they were, and nothing else of the try stays.

#### Scenario: What cannot be used

- **WHEN** an earlier version is installed, and `sh install.sh` runs while the server answers with 404 for the archive or for `SHA256SUMS`, breaks one of the two downloads off, gives an archive with one other byte, gives a `SHA256SUMS` without a line for the archive, gives with a checksum that fits an archive that cannot be unpacked, one without `hivemind` or one without `THIRD-PARTY-NOTICES.txt`, or gives a program that prints another version, each in a case of its own
- **THEN** each ends with a status other than 0, its standard error names the file or the version that it could not use and says that the download failed, that the checksum differs, that the line is missing, that the archive cannot be unpacked, that the file is missing in the archive, or that the version is another one, `~/.local` holds the earlier program and its notices alone, with the bytes that they had, and no file of the try is left in the folder for temporary files

#### Scenario: A folder that cannot be written

- **WHEN** an earlier version is installed and `~/.local/bin` has the mode 500, in another case `~/.local/share/doc/hivemind` has it, in a third an earlier program stands at the place without notices and `~/.local/share` is empty and has the mode 500, and `sh install.sh` runs
- **THEN** each ends with a status other than 0, its standard error names the folder that it could not make or write, and `~/.local` holds the files that it held, with the bytes that they had, and no other

#### Scenario: The folder of the try

- **WHEN** the program of the archive writes down the path by which it was started, `TMPDIR` names a folder outside `~/.local`, and `sh install.sh` runs
- **THEN** it ends with 0, and that path is in a folder below `~/.local/bin`

#### Scenario: An older C library

- **WHEN** the program of the archive ends with a status other than 0 at `--version` and the start prints ``version `GLIBC_2.39' not found``, and `sh install.sh` runs
- **THEN** it ends with a status other than 0, its standard error holds what the start printed and names the C library of Ubuntu 24.04, and `~/.local` holds neither `hivemind` nor `THIRD-PARTY-NOTICES.txt`

#### Scenario: A program that does not start for another reason

- **WHEN** the program of the archive ends with a status other than 0 at `--version` and the start prints `Permission denied`, and `sh install.sh` runs
- **THEN** it ends with a status other than 0, its standard error holds `Permission denied` and does not name the C library, and `~/.local` holds neither `hivemind` nor `THIRD-PARTY-NOTICES.txt`

#### Scenario: An archive that differs is not run

- **WHEN** the archive holds a program that writes a file when it starts, and its checksum differs from the line in `SHA256SUMS`, and `sh install.sh` runs
- **THEN** that file is not there

### Requirement: The install script says where the program is and whether the shell finds it

After an installation the script prints the version and the full path of the program. When the shell does not find that program under the name `hivemind`, it says so: that the folder is not in `PATH`, or which other program the shell finds.

#### Scenario: The shell finds it

- **WHEN** `sh install.sh` ended with 0
- **THEN** its standard output holds the version and the full path of `~/.local/bin/hivemind`, and nothing on `PATH`

#### Scenario: The folder is not in `PATH`

- **WHEN** `PATH` does not hold `~/.local/bin`, and `sh install.sh` runs
- **THEN** it ends with 0, and its output says that `~/.local/bin` is not in `PATH`

#### Scenario: Another program of the name

- **WHEN** `/opt/tools/hivemind` is a program, `/opt/tools` stands in `PATH` before `~/.local/bin`, and `sh install.sh` runs
- **THEN** it ends with 0, and its output names `/opt/tools/hivemind` as the program that the shell finds

### Requirement: An installation over an earlier one replaces the program at its place

The package and the install script put the new program at the place of the earlier one as a new file and with one rename. At each moment a whole program stands there, and a process that runs the earlier one goes on. The earlier one is replaced whether its version is the lower or the higher one. A link at the place gives way to the program, and what it named stays as it was. The hook of `hivemind hook add` names the place, so it stands after the update as before.

#### Scenario: The steps of the replacement

- **WHEN** the install script and the script `postinstall` of the package are read
- **THEN** each writes the new program under another name in the folder of the place or in a folder below it, the one command of each that changes the place is an `mv` of that file onto it, and no command deletes the place

#### Scenario: The program runs during the update

- **WHEN** the version `0.1.0` is installed and a process of it runs, and the package of `0.2.0` is installed, and in another case the `install.sh` of `0.2.0` runs on Linux
- **THEN** the process still runs, the place is another file than before, and `hivemind --version` there prints `hivemind 0.2.0`

#### Scenario: An older release over a newer one

- **WHEN** the version `0.2.0` is installed, and the package of `0.1.0` is installed, and in another case the `install.sh` of `0.1.0` runs on Linux
- **THEN** the installation ends with 0, and `hivemind --version` at the place prints `hivemind 0.1.0`

#### Scenario: The hook after an update

- **WHEN** `hivemind hook add` ran with the program at the place, and a newer version is installed
- **THEN** `hivemind hook show` prints the place in the line `hook`, and the file that the hook names is the newer version

#### Scenario: A link at the place

- **WHEN** the place is a link to the program `/opt/hivemind-build/hivemind`, and the package is installed, and in another case the install script runs
- **THEN** the place is a file of its own with the new program, and `/opt/hivemind-build/hivemind` has the bytes that it had

### Requirement: A folder at the place of the program is left alone

When a folder, or a link to one, stands at the place of the program, the installation fails and changes nothing. The install script says that a folder stands there and names it.

#### Scenario: A folder of that name

- **WHEN** the place is a folder that holds a file, in another case a link to such a folder, and the package is installed, and in two more cases the install script runs
- **THEN** each installation fails, the folder holds that file alone, no file is at the place of the notices, and the standard error of the install script holds the full path of the place and says that a folder stands there

### Requirement: The readme gives the lines that install the newest release

`README.md` holds a section "Installing" before its section "Setting a computer up". For macOS and for Linux it gives the lines that download the newest release and install it. The lines of each system run nothing that was not downloaded whole. Those for macOS compare the package with `SHA256SUMS` before they install it, and install nothing when a line before failed. Those for Linux save `install.sh` as a file and start it only after its download ended with 0. The section says that the same lines bring a newer version, how the address of one version is written, that the program for macOS needs macOS 11.0 or a newer one, that the program for Linux needs the C library of Ubuntu 24.04 or a newer one, that there is no program for Windows, and how the program is built where no file of a release fits.

#### Scenario: The lines of the readme

- **WHEN** the lines for macOS run on a Mac, and those for Linux on Linux with x86-64 and with arm64, after a release came out
- **THEN** each ends with 0, and `hivemind --version` prints the version of the latest release from the place of the program

#### Scenario: A package that differs from its checksum

- **WHEN** the lines for macOS run, and the package that arrives has another byte than the released one
- **THEN** they end with a status other than 0, and `installer` was not started

#### Scenario: A download that fails

- **WHEN** the lines for macOS run while the download of the package, and in another case that of `SHA256SUMS`, is answered with 404 or breaks off, and the lines for Linux run while the download of `install.sh` is answered with 404 or breaks off after some of its lines arrived
- **THEN** each time they end with a status other than 0, `installer` was not started, and no line of `install.sh` ran

#### Scenario: What the section says

- **WHEN** `README.md` is read
- **THEN** the section "Installing" stands before the section "Setting a computer up", its lines download from `releases/latest/download` of the repository, and it holds each of the statements that the requirement names, with `releases/download/v0.1.0` as the address of one version

### Requirement: The readme says what macOS does with a package without a signature of Apple

The section says that the package carries no signature of Apple and is not notarized, that macOS therefore does not open it the first time when a browser downloaded it, and that the person opens it in the System Settings, under Privacy & Security, with Open Anyway, after a try to open it. It says that the lines of the section, which download with `curl`, do not meet this.

#### Scenario: A package from a browser

- **WHEN** a person downloads `hivemind-macos.pkg` with a browser, opens it in the Finder, and follows the section
- **THEN** macOS shows at the first try what the section says, and after the last step of the section the installer opens and `/usr/local/bin/hivemind` is there

#### Scenario: The words on the block

- **WHEN** the section is read
- **THEN** it holds each of the statements that the requirement names

### Requirement: The readme says where the notices of the libraries are

The section says that `THIRD-PARTY-NOTICES.txt` holds the licences of the libraries in the program, and names the place of the notices on each system and the file of that name in each release.

#### Scenario: The words on the notices

- **WHEN** the section is read
- **THEN** it names `THIRD-PARTY-NOTICES.txt` with what it holds, `/usr/local/share/doc/hivemind` for macOS, `~/.local/share/doc/hivemind` for Linux, and the release

### Requirement: The readme says how a hook of another build comes to name the installed program

The section says that a hook which a build in another folder added goes on naming that build after an installation. It gives the line for each system that makes the hook name the installed program: `/usr/local/bin/hivemind hook add` on macOS and `~/.local/bin/hivemind hook add` on Linux.

#### Scenario: The line on each system

- **WHEN** the settings of Claude Code hold the hook that `/opt/hivemind-build/hivemind hook add` put in, the program is installed, `/opt/hivemind-build` stands in `PATH` before the folder of the place, and the line of the section runs on macOS, and in another case on Linux
- **THEN** it ends with 0, and the settings hold one hook of `hivemind`, whose `command` is the full path of the place

#### Scenario: The words on the hook

- **WHEN** the section is read
- **THEN** it says that the hook of a build in another folder goes on naming that build, and gives the two lines that the requirement names

### Requirement: The readme says how the program is taken away

The section gives `hivemind hook remove` and, after it, the line that deletes the program and the folder of its notices on each system. That line runs only when `hivemind hook remove` ended with 0. The section names `~/.hivemind` as the folder that stays with the settings, the key and the records.

#### Scenario: The lines on each system

- **WHEN** the program was installed and the hook was added, and the lines of the section run on macOS, and in another case on Linux
- **THEN** the settings of Claude Code hold no hook of `hivemind`, no file is at the place of the program, the folder `hivemind` of the notices is gone, and `~/.hivemind` is as it was

#### Scenario: A hook that cannot be taken out

- **WHEN** the program is installed, the settings file of Claude Code is `[]`, and the lines of the section run on macOS, and in another case on Linux
- **THEN** they end with a status other than 0, and the program and its notices are at their places

#### Scenario: The words on the folder that stays

- **WHEN** the section is read
- **THEN** it names `~/.hivemind` as the folder that stays, with the settings, the key and the records in it
