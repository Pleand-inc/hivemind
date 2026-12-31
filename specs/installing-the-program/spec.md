# installing-the-program

## Purpose

States what the install script of a release does on a Mac and on a computer with Linux: what it puts where, what it refuses, what an installation over an earlier one does, and which versions stay. It also states what `README.md` says of it. The command that brings another version later is in the spec `updating-the-program`.

The install script is `install.sh` of a release, as the spec `releases` states it. The folder of a version is `~/.local/share/hivemind/versions/<version>`. It holds the program `hivemind` and the notices, the file `THIRD-PARTY-NOTICES.txt` of the release. The place of the program is `~/.local/bin/hivemind`, and the version in use is the one whose program the link at the place names. While no such link is there, no version is in use. A version is whole when its folder holds both files and its program, started with `--version`, prints that version. The releases up to `0.4.0` had a package for macOS, which put the program at `/usr/local/bin/hivemind` and the notices into `/usr/local/share/doc/hivemind`. On Linux they put the program as a file at the place and the notices into `~/.local/share/doc/hivemind`.

In the scenarios on the install script the computer runs Linux on x86-64 and holds no `hivemind`, and `~/.local/bin` is in `PATH`, unless a scenario says otherwise.

## Requirements

### Requirement: An installation puts the notices of the libraries on the computer

The script puts `THIRD-PARTY-NOTICES.txt` of its release into the folder of the version, with the mode 644.

#### Scenario: The notices on macOS

- **WHEN** the computer runs macOS, `~/.local` does not exist, the umask is 077, and `sh install.sh` runs
- **THEN** the folder of the version holds `hivemind` and `THIRD-PARTY-NOTICES.txt` alone, and the second has the mode 644 and the bytes of the one of the release

#### Scenario: The notices on Linux

- **WHEN** `~/.local` does not exist, the umask is 077, and `sh install.sh` runs
- **THEN** the folder of the version holds `hivemind` and `THIRD-PARTY-NOTICES.txt` alone, and the second has the mode 644 and the bytes of the one of the release

#### Scenario: The notices of an earlier version

- **WHEN** the version `0.5.0` is installed, the notices of `0.6.0` differ from its own, and the `install.sh` of `0.6.0` runs
- **THEN** the folder of each of the two versions holds the notices of its own release

### Requirement: Both halves of the program for macOS carry a signature without an identity

Each half has a signature that is made ad hoc and names nobody.

#### Scenario: The signature of each half

- **WHEN** `codesign --verify --strict --all-architectures` runs for the program of the archive for macOS, and `codesign -dv` for each of its two halves
- **THEN** the first ends with 0, and the others name the signature `adhoc` and no team

### Requirement: The install script puts the program of the computer at `~/.local/bin/hivemind`

On macOS and on Linux the script downloads the archive for the system and the processor of the computer and puts its program into the folder of the version, with the mode 755. The place is a symbolic link that names this program by its full path. The script makes the folders on the way that are not there. It asks for no rights of an administrator.

#### Scenario: Each processor

- **WHEN** `sh install.sh` runs on a computer whose `uname -s` is `Linux` and whose `uname -m` is `x86_64`, in two more cases `aarch64` and `arm64`, and in two more cases on macOS with `arm64` and with `x86_64`
- **THEN** it ends with 0, the place is a link that names `hivemind` in the folder of the version by its full path, and that program has the mode 755 and the bytes of the one of `hivemind-linux-amd64.tar.gz` in the first case, of `hivemind-linux-arm64.tar.gz` in the next two, and of `hivemind-macos.tar.gz` in the last two

#### Scenario: A home folder without `.local`

- **WHEN** `~/.local` does not exist, the umask is 077, and `sh install.sh` runs
- **THEN** it ends with 0, and the program that `~/.local/bin/hivemind` names has the mode 755

#### Scenario: No rights of an administrator

- **WHEN** `sh install.sh` runs as a user who is not root and for whom each call of `sudo` fails
- **THEN** it ends with 0, the program is at its place, and `sudo` was not called

### Requirement: The install script of a release installs that release

The script takes the archive and the checksums of the release that it belongs to, also when a newer one is there.

#### Scenario: A newer release is there

- **WHEN** the latest release is `0.2.0`, and the `install.sh` of the release `0.1.0` runs
- **THEN** `~/.local/bin/hivemind --version` prints `hivemind 0.1.0`, and nothing was downloaded from `releases/latest`

#### Scenario: The script in a release

- **WHEN** the step that writes the `install.sh` of a release runs for the version `0.1.0`
- **THEN** the script that it writes names the version `0.1.0`, and differs from `release/install.sh` in that version alone

### Requirement: The install script refuses a computer without a program

On another system than macOS and Linux, on a macOS older than 11.0, and on another processor than x86-64 and arm64, the script downloads nothing, changes nothing and ends with a status other than 0. It names what it found, and on an older macOS also the one that `hivemind` needs.

#### Scenario: macOS

- **WHEN** `sh install.sh` runs on macOS 10.15.7, and in two more cases on 11.0 and 26.0
- **THEN** in the first case it ends with a status other than 0, its standard error names `10.15.7` and says that `hivemind` needs macOS 11.0 or a newer one, nothing was downloaded, and `~/.local` is as it was, and in the two others it ends with 0

#### Scenario: Another system and another processor

- **WHEN** `uname -s` is `FreeBSD`, and in another case `uname -m` is `riscv64`, and `sh install.sh` runs
- **THEN** it ends with a status other than 0, its standard error holds `FreeBSD` or `riscv64`, nothing was downloaded, and `~/.local` is as it was

### Requirement: The install script puts no program in place that it did not check

Before a downloaded program gets into the folder of its version, the script compares the archive with its line in `SHA256SUMS` and starts the unpacked program once with `--version`. It unpacks and starts the program in a folder below `~/.local/share/hivemind`, and not in the folder for temporary files, which can forbid to start programs. When a download fails, when the archive differs from its checksum or has no line there, when the archive cannot be unpacked or lacks one of its two files, when the program does not start or prints another version than that of the script, and when the folder of the place or that of the versions cannot be made or written, it ends with a status other than 0 and says which of these it met. Of a program that does not start it prints what the start printed, and it names the C library when the start named it, and in no other case. The place and each version on the computer stay as they were, and nothing else of the try stays.

#### Scenario: What cannot be used

- **WHEN** an earlier version is in use and another one is on the computer, and `sh install.sh` runs while the server answers with 404 for the archive or for `SHA256SUMS`, breaks one of the two downloads off, gives an archive with one other byte, gives a `SHA256SUMS` without a line for the archive, gives with a checksum that fits an archive that cannot be unpacked, one without `hivemind` or one without `THIRD-PARTY-NOTICES.txt`, or gives a program that prints another version, each in a case of its own
- **THEN** each ends with a status other than 0, its standard error names the file or the version that it could not use and says that the download failed, that the checksum differs, that the line is missing, that the archive cannot be unpacked, that the file is missing in the archive, or that the version is another one, `~/.local` holds the link and the two files of each of the two earlier versions alone, as they were, and no file of the try is left in the folder for temporary files

#### Scenario: A damaged version that cannot be put right

- **WHEN** an earlier version is in use, the folder of the version of the script is there without its program, and `sh install.sh` runs while the server answers with 404 for the archive
- **THEN** it ends with a status other than 0, and `~/.local` holds what it held, as it was, and nothing else

#### Scenario: A folder that cannot be written

- **WHEN** an earlier version is installed and `~/.local/bin` has the mode 500, in another case `~/.local/share/hivemind/versions` has it, in a third a program stands as a file at the place and `~/.local/share` is empty and has the mode 500, in a fourth `~/.local` is empty and has it, and `sh install.sh` runs
- **THEN** each ends with a status other than 0, its standard error names the folder that it could not make or write, and `~/.local` holds what it held, as it was, and nothing else

#### Scenario: The folder of the try

- **WHEN** the program of the archive writes down each path by which it was started, the program `tar` writes down the folder into which it unpacks, `TMPDIR` names a folder outside `~/.local`, and `sh install.sh` runs
- **THEN** it ends with 0, the program was started once, and that path and the folder of the unpacking are below `~/.local/share/hivemind`

#### Scenario: An older C library

- **WHEN** the program of the archive ends with a status other than 0 at `--version` and the start prints ``version `GLIBC_2.39' not found``, and `sh install.sh` runs
- **THEN** it ends with a status other than 0, its standard error holds what the start printed and names the C library of Ubuntu 24.04, and `~/.local`, which was not there before, is not there

#### Scenario: A program that does not start for another reason

- **WHEN** the program of the archive ends with a status other than 0 at `--version` and the start prints `Permission denied`, and `sh install.sh` runs
- **THEN** it ends with a status other than 0, its standard error holds `Permission denied` and does not name the C library, and `~/.local`, which was not there before, is not there

#### Scenario: An archive that differs is not run

- **WHEN** the archive holds a program that writes a file when it starts, and its checksum differs from the line in `SHA256SUMS`, and `sh install.sh` runs
- **THEN** that file is not there

### Requirement: The install script says where the program is and whether the shell finds it

When the script ends with 0, it has printed the version and the full path of the place. When the shell does not find that program under the name `hivemind`, it says so: that the folder is not in `PATH`, or which other program the shell finds. Where the folder is not in `PATH`, it gives the line `export PATH="$HOME/.local/bin:$PATH"` and says that the line belongs into the file that the shell reads at its start. It changes no such file.

#### Scenario: The shell finds it

- **WHEN** `sh install.sh` ended with 0
- **THEN** its standard output holds the version and the full path of `~/.local/bin/hivemind`, and nothing on `PATH`

#### Scenario: The folder is not in `PATH`

- **WHEN** `PATH` does not hold `~/.local/bin`, the home folder holds a `.zshrc`, a `.bashrc` and a `.profile`, and `sh install.sh` runs
- **THEN** it ends with 0, its output says that `~/.local/bin` is not in `PATH`, holds the line of the requirement and says that it belongs into the file that the shell reads at its start, the three files are as they were, and the home folder holds nothing new but `.local`

#### Scenario: Another program of the name

- **WHEN** `/opt/tools/hivemind` is a program, `/opt/tools` stands in `PATH` before `~/.local/bin`, and `sh install.sh` runs
- **THEN** it ends with 0, and its output names `/opt/tools/hivemind` as the program that the shell finds

### Requirement: An installation over an earlier one replaces the program at its place

The script makes the link to the new version under another name and renames it onto the place, so at each moment a whole program stands there. The version in use is replaced whether it is the lower or the higher one. A file at the place, such as the program of a release up to `0.4.0`, gives way to the link. So does another link, and what it named stays as it was. The hook of `hivemind hook add` names the place, so it stands after the update as before.

#### Scenario: The steps of the replacement

- **WHEN** the install script is read
- **THEN** it makes the link under another name in a folder below that of the place, the one command that changes the place is an `mv` of that link onto it, no command deletes the place, and a file in the folder of a version that is there is changed by an `mv` onto it alone

#### Scenario: The program runs during the update

- **WHEN** the version `0.5.0` is installed and a process of it runs, and the `install.sh` of `0.6.0` runs, and in another case that process runs from a file at the place
- **THEN** the process still runs, the place is a link, and `hivemind --version` there prints `hivemind 0.6.0`

#### Scenario: An older release over a newer one

- **WHEN** the version `0.6.0` is installed, and the `install.sh` of `0.5.0` runs
- **THEN** it ends with 0, and `hivemind --version` at the place prints `hivemind 0.5.0`

#### Scenario: The hook after an update

- **WHEN** `hivemind hook add` ran with the program at the place, and a newer version is installed
- **THEN** `hivemind hook show` prints the place in the line `hook`, and the program that the hook names is the newer version

#### Scenario: A link at the place

- **WHEN** the place is a link to the program `/opt/hivemind-build/hivemind`, and the install script runs
- **THEN** the place is a link to the program in the folder of the version, and `/opt/hivemind-build/hivemind` has the bytes that it had

### Requirement: A folder at the place of the program is left alone

When a folder, or a link to one, stands at the place of the program, the installation fails and changes nothing. The install script says that a folder stands there and names it.

#### Scenario: A folder of that name

- **WHEN** the place is a folder that holds a file, in another case a link to such a folder, and the install script runs
- **THEN** it ends with a status other than 0, the folder holds that file alone, `~/.local/share/hivemind` does not exist, and the standard error holds the full path of the place and says that a folder stands there

### Requirement: The readme gives the lines that install the newest release

`README.md` holds a section "Installing" before its section "Setting a computer up". For macOS and Linux alike it gives the lines that save `install.sh` of the newest release as a file and start it only after its download ended with 0. The section says that the same lines bring a newer version where the installed one is `0.4.0` or older and has no `hivemind update`, how the address of one version is written, that the program for macOS needs macOS 11.0 or a newer one, that the program for Linux needs the C library of Ubuntu 24.04 or a newer one, that there is no program for Windows, and how the program is built where no file of a release fits.

#### Scenario: The lines of the readme

- **WHEN** the lines run on a Mac, and on Linux with x86-64 and with arm64, after a release came out
- **THEN** each time they end with 0, and `hivemind --version` prints the version of the latest release from the place of the program

#### Scenario: A download that fails

- **WHEN** the lines run while the download of `install.sh` is answered with 404, and in another case breaks off after some of its lines arrived
- **THEN** each time they end with a status other than 0, and no line of `install.sh` ran

#### Scenario: What the section says

- **WHEN** `README.md` is read
- **THEN** the section "Installing" stands before the section "Setting a computer up", its lines download from `releases/latest/download` of the repository, and it holds each of the statements that the requirement names, with `releases/download/v0.5.0` as the address of one version

### Requirement: The readme says where the notices of the libraries are

The section says that `THIRD-PARTY-NOTICES.txt` holds the licences of the libraries in the program, and names the folder of a version and the file of that name in each release.

#### Scenario: The words on the notices

- **WHEN** the section is read
- **THEN** it names `THIRD-PARTY-NOTICES.txt` with what it holds, `~/.local/share/hivemind/versions/<version>`, and the release

### Requirement: The readme says how a hook of another build comes to name the installed program

The section says that a hook which a build in another folder added goes on naming that build after an installation. It gives the line that makes the hook name the installed program: `~/.local/bin/hivemind hook add`.

#### Scenario: The line on each system

- **WHEN** the settings of Claude Code hold the hook that `/opt/hivemind-build/hivemind hook add` put in, the program is installed, `/opt/hivemind-build` stands in `PATH` before the folder of the place, and the line of the section runs on macOS, and in another case on Linux
- **THEN** it ends with 0, and the settings hold one hook of `hivemind`, whose `command` is the full path of the place

#### Scenario: The words on the hook

- **WHEN** the section is read
- **THEN** it says that the hook of a build in another folder goes on naming that build, and gives the line that the requirement names

### Requirement: The readme says how the program is taken away

The section gives `~/.local/bin/hivemind hook remove` and, after it, the line that deletes the place and `~/.local/share/hivemind` with every version. That line runs only when the first one ended with 0. The section names `~/.hivemind` as the folder that stays with the settings, the key and the records.

#### Scenario: The lines on each system

- **WHEN** two versions were installed and the hook was added, `~/.local/bin` is not in `PATH`, and the lines of the section run on macOS, and in another case on Linux
- **THEN** the settings of Claude Code hold no hook of `hivemind`, nothing is at the place of the program, `~/.local/share/hivemind` is gone, and `~/.hivemind` is as it was

#### Scenario: A hook that cannot be taken out

- **WHEN** the program is installed, the settings file of Claude Code is `[]`, and the lines of the section run on macOS, and in another case on Linux
- **THEN** they end with a status other than 0, and the place and the folder of the version are as they were

#### Scenario: The words on the folder that stays

- **WHEN** the section is read
- **THEN** it names `~/.hivemind` as the folder that stays, with the settings, the key and the records in it

### Requirement: The notices of an earlier release go from their old place

After an installation that changed the version in use, `~/.local/share/doc/hivemind/THIRD-PARTY-NOTICES.txt` is gone, and the folder `~/.local/share/doc/hivemind` too when nothing else was in it. The folders above it stay. When the file cannot be deleted, the script says so, names it and ends with 0, because the new version is in use.

#### Scenario: The notices of `0.4.0` on Linux

- **WHEN** the program of `0.4.0` is a file at the place, its notices are in `~/.local/share/doc/hivemind`, and `sh install.sh` runs, and in another case that folder holds the file `other` too
- **THEN** it ends with 0, `~/.local/share/doc/hivemind` is gone in the first case and holds `other` alone in the second, and `~/.local/share/doc` is there

#### Scenario: Notices that cannot be deleted

- **WHEN** the same program and notices are there, `~/.local/share/doc/hivemind` has the mode 500, and `sh install.sh` runs
- **THEN** it ends with 0, its standard error names that file, and the place is a link to the program of the new version

### Requirement: The version that was in use before stays, and the others are deleted

After an installation that changed the version in use, `~/.local/share/hivemind/versions` holds that version and the one that was in use before it, and no other. When no version was in use before, as where the program of a release up to `0.4.0` was a file at the place, it holds the new one alone. An installation that was killed after it changed the link leaves the others there, and the next one that changes the version in use deletes them. An installation that puts a damaged version in use whole again deletes none. When a folder of a version cannot be deleted, the script says so, names it and ends with 0, because the new version is in use.

#### Scenario: Three versions one after another

- **WHEN** `0.5.0`, `0.6.0` and `0.7.0` are installed one after another
- **THEN** the folders of `0.6.0` and `0.7.0` are there, and that of `0.5.0` is not

#### Scenario: A newer version after a way back

- **WHEN** `0.5.0` and `0.6.0` are installed, `0.5.0` is put in use again, and `0.7.0` is installed
- **THEN** the folders of `0.5.0` and `0.7.0` are there, and that of `0.6.0` is not

#### Scenario: A version that came into use while the script began

- **WHEN** `0.5.0` and `0.6.0` are installed, `0.6.0` is in use when the `install.sh` of `0.7.0` starts, and another installation puts `0.5.0` in use before that script marks that it runs
- **THEN** the folders of `0.5.0` and `0.7.0` are there, that of `0.6.0` is not, and the output holds `hivemind update 0.5.0`

#### Scenario: A file at the place

- **WHEN** the folders of `0.5.0` and `0.6.0` are there, the program of `0.4.0` is a file at the place, and `0.7.0` is installed
- **THEN** `hivemind --version` at the place prints `hivemind 0.7.0`, the folder of `0.7.0` is the one that is there, and the output of the installation holds no `hivemind update`

#### Scenario: More than two versions

- **WHEN** the folders of `0.4.8`, `0.4.9` and `0.5.0` are there, `0.5.0` is in use, and `0.6.0` is installed
- **THEN** the folders of `0.5.0` and `0.6.0` are there, and no other

#### Scenario: The version in use is damaged

- **WHEN** `0.5.0` and `0.6.0` are installed, the program of `0.6.0` is deleted from its folder, and the `install.sh` of `0.6.0` runs
- **THEN** `hivemind --version` at the place prints `hivemind 0.6.0`, and the folder of `0.5.0` is there

#### Scenario: A version that cannot be deleted

- **WHEN** `0.5.0` and `0.6.0` are installed, the folder of `0.5.0` has the mode 500, and the `install.sh` of `0.7.0` runs
- **THEN** it ends with 0, its standard error names the folder of `0.5.0`, and `hivemind --version` at the place prints `hivemind 0.7.0`

### Requirement: A program that runs outlives the folder of its version

A process of `hivemind` that was started by the place goes on after the folder of its version was deleted. What it starts from then on is the version in use.

#### Scenario: A companion of a version that was deleted

- **WHEN** `0.5.0` is in use while a session is open, `0.6.0` and `0.7.0` are installed, and the server then has a work
- **THEN** the companion of the session is the process that it was, the agent is started for the work, and the watcher of its session runs the program of `0.7.0`

### Requirement: A version that is on the computer is put in use without a download

When the version of the script is whole on the computer and not in use, the script changes the link and downloads nothing. When its folder is there and the version is not whole, the script downloads it and puts its two files in place.

#### Scenario: The version before

- **WHEN** `0.5.0` and `0.6.0` are installed, and the `install.sh` of `0.5.0` runs while the server gives no answer
- **THEN** it ends with 0, nothing was asked of the server, `hivemind --version` at the place prints `hivemind 0.5.0`, and the folder of `0.6.0` is there

#### Scenario: A version that is not whole

- **WHEN** `0.5.0` and `0.6.0` are installed, the program of `0.5.0` ends with 1, in another case prints `hivemind 0.4.9`, and in a third its notices are gone, and the `install.sh` of `0.5.0` runs
- **THEN** each time it ends with 0, and the folder of `0.5.0` holds the two files of the archive with their bytes

### Requirement: An installation of the version in use changes nothing

When the version of the script is in use and whole, the script says that it is in use already, downloads nothing and changes nothing. It ends with 0.

#### Scenario: The same version again

- **WHEN** `0.5.0` and `0.6.0` are installed, and the `install.sh` of `0.6.0` runs again
- **THEN** it ends with 0, its standard output says that `0.6.0` is in use already, nothing was downloaded, and `~/.local` holds what it held, as it was

### Requirement: One installation runs at a time

While an installation runs for a home folder, a second one downloads nothing, changes nothing, ends with a status other than 0 and says that another one runs. It names the file that marks the running one, and says that the file can be deleted when none runs. A mark whose process is gone holds no installation back.

#### Scenario: Two installations at the same time

- **WHEN** `0.4.9` and `0.5.0` are on the computer, the `install.sh` of `0.6.0` waits for its download, and that of `0.7.0` runs meanwhile
- **THEN** the second ends with a status other than 0, its standard error says that another installation runs, names a file below `~/.local/share/hivemind` and says that it can be deleted when none runs, it downloaded nothing, `~/.local` holds what it held before the second began, as it was, and the first ends with 0 and leaves `0.6.0` in use

#### Scenario: An installation that was killed

- **WHEN** the `install.sh` of `0.6.0` was ended with `kill -9` during its download, and that of `0.7.0` runs
- **THEN** it ends with 0, and `~/.local/share/hivemind` holds the folder `versions` alone, with the folder of `0.7.0` alone in it

### Requirement: An installation says how to go back

After an installation that changed the version in use, the script names the version that was in use before and gives the command `hivemind update <version>` that puts it in use again. When no version was in use before, it says nothing of a way back.

#### Scenario: With and without a version before

- **WHEN** `0.5.0` is installed on a computer without `hivemind`, and then `0.6.0`
- **THEN** the standard output of the second holds `hivemind update 0.5.0`, and that of the first holds no `hivemind update`

### Requirement: The install script tells a Mac of the program of the package

When a program stands at `/usr/local/bin/hivemind` on macOS at the end of a run that ends with 0, also of one that found its version in use already, and it is not the one at the place, the script says that a package of an earlier release put it there. It gives the line `<the full path of the place> hook add` for a person whose hook names the earlier program. It gives `sudo rm -r /usr/local/bin/hivemind /usr/local/share/doc/hivemind` as the line that deletes that program, and says to run it when no session of Claude Code is open that began before, because such a session goes on calling the earlier program. The script runs neither line.

#### Scenario: A Mac with the program of the package

- **WHEN** a program stands at `/usr/local/bin/hivemind` on macOS, the settings of Claude Code hold no hook, and `sh install.sh` runs, and then runs again
- **THEN** each time it ends with 0, its standard output says that a package of an earlier release put that program there, holds the first line with the words that it is for a person whose hook names that program, and holds the second line with the words on when it is run, that program and the settings of Claude Code are as they were, and `sudo` was not called

#### Scenario: Nothing to tell

- **WHEN** nothing stands at `/usr/local/bin/hivemind` on macOS, in another case a link to the place stands there, in a third a program stands there on Linux, and `sh install.sh` runs
- **THEN** each time it ends with 0, and its output does not name `/usr/local/share/doc/hivemind`

### Requirement: The readme says that the program for macOS carries no signature of Apple

The section says that the program carries no signature of Apple and is not notarized, that macOS can therefore block a copy that a browser downloaded, and that the lines of the section, which download with `curl`, do not meet this.

#### Scenario: The words on the signature

- **WHEN** the section is read
- **THEN** it holds each of the statements that the requirement names

### Requirement: The readme says how a Mac leaves the package

The section says that the releases up to `0.4.0` had a package for macOS, and that its program stays at `/usr/local/bin/hivemind` after an installation. It gives the two lines of the requirement "The install script tells a Mac of the program of the package", with `~/.local/bin/hivemind` as the place, and says when each is run.

#### Scenario: The words on the package

- **WHEN** the section is read
- **THEN** it holds each of the statements and the two lines that the requirement names

### Requirement: A version that came into use stays when the script ends early

When the script cannot write its output, or gets the signal `HUP`, `INT`, `PIPE` or `TERM`, after it renamed the link onto the place, it ends with a status other than 0, and the new version stays in use and whole. The version that was in use before stays on the computer too, and nothing else of the try stays. Another version can stay until the next installation that changes the version in use.

#### Scenario: An output that cannot be written

- **WHEN** `0.5.0` is in use, and the `install.sh` of `0.6.0` runs with a standard output that is closed, and in another case with one whose reader is gone while the signal `PIPE` is ignored
- **THEN** it ends with a status other than 0, `hivemind --version` at the place prints `hivemind 0.6.0`, and `~/.local` holds the link and the two files of each of the two versions alone

#### Scenario: A reader that leaves after the first line

- **WHEN** `0.5.0` is in use, the `install.sh` of `0.6.0` runs, and the reader of its standard output leaves after the first line, once with the signal `PIPE` ignored and once without
- **THEN** it ends with a status other than 0, `hivemind --version` at the place prints `hivemind 0.6.0`, and `~/.local` holds the link and the two files of each of the two versions alone

#### Scenario: A signal right after the new version came into use

- **WHEN** `0.5.0` is in use, and the `install.sh` of `0.6.0` gets the signal `HUP`, `INT`, `PIPE` or `TERM`, each in a case of its own, while the command that renames the link onto the place ends
- **THEN** the script ends with 129, 130, 141 or 143, `hivemind --version` at the place prints `hivemind 0.6.0`, and `~/.local` holds the link and the two files of each of the two versions alone
