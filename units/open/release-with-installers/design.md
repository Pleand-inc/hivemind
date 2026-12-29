# Design

## Context

- The workspace has the version `0.1.0` in `Cargo.toml`, and `hivemind --version` prints `hivemind 0.1.0`. The repository has no tag and no release. A person builds the program and puts it into a folder of their `PATH`.
- `hivemind hook add` writes the path by which the program was called into the settings of Claude Code, and a link there as the link. Where a hook of `hivemind` stands already, it puts the new one in the place of the first and takes the others out. A program that moves leaves the hook at the old path until the command is given again.
- The spec `asking-while-a-session-is-open` holds what an update does to open sessions: a companion goes on with the program that it began with, and a session that is opened after that gets the new one. An installation therefore has to leave a running program whole.
- The program is for unix alone. Its tests run on Ubuntu 24.04 with x86-64 and on macOS 26 with arm64. It holds the library aws-lc, which is written in C, so each build needs a compiler of C.
- `node code-checks/scripts/check-workflows.ts` refuses a job whose runner is not one label that it can read, so the jobs of a release cannot take their runners from a matrix. It takes each allowed runner with a flag `--runner` of its own.
- Tried on macOS 27.2.1 on 2026-12-29 with a program of one line in C, built for both processors and joined with `lipo`: `codesign --verify --all-architectures` ended with 1 and said that the code is not signed at all, because the linker had signed the half for arm64 and not the one for x86-64. After `codesign --force --sign -` it ended with 0.
- Tried there with the same program: a package of `pkgbuild --root` with the file `usr/local/bin/hivemind` lists `/usr`, `/usr/local` and `/usr/local/bin` with the owner root and the mode 755, and its `PackageInfo` says `overwrite-permissions="true"`. Nothing was installed in this trial.
- `rustc --print deployment-target` of Rust 1.100.1, the `RUST_RELEASE` of `checks.yml`, gives 11.0 for `aarch64-apple-darwin` and 10.12 for `x86_64-apple-darwin`. With `MACOSX_DEPLOYMENT_TARGET=11.0` a small program that it built for each of the two names 11.0 as `minos`.
- Tried on macOS 27.2.1 on 2026-12-29 with a package whose one step does nothing, and `installer -target CurrentUserHomeDirectory`: with `99.0` as the oldest version in `allowed-os-versions` it ended with 1 and printed `Cannot install on volume / because it is disabled.` With a script of `installation-check` that refuses it ended with 1 and printed the message of that script.
- `cargo tree` with the edges `normal,no-proc-macro` gave, on 2026-12-29, 62 libraries for the program on macOS and 56 on Linux, the same for both processors of a system. 53 are in both, 9 on macOS alone and 3 on Linux alone. The packages of two of them, `objc2-core-foundation` and `objc2-io-kit` 0.3.2, hold no file of a licence.

## Decisions

### A push to `main` starts the release, and the change that is released raises the version

Reason: `main` takes changes only through a pull request from `develop`, so the merge is the act of releasing. A second act could be forgotten, and `main` and the latest release would differ.

Rejected:

- A start by hand. It is needed where a job holds a key and has to be guarded. This release holds none.
- A push of a tag, which is that second act.
- A version that counts the commits. It needs no hand, but it says nothing of what changed, and the program would have to be told it at the build.

Cost: a pull request into `main` that forgot the version fails, and a commit that raises it in `Cargo.toml` and in `Cargo.lock` follows.

### A version is new only when it is higher than each released one

Reason: the files of a released version then never change, and the release that was made last is also the highest, so `latest` means both.

Three numbers and nothing after them. Reason: `sort -V` puts `1.0.0-rc.1` after `1.0.0`, and no use for a version before a release was found.

A tag that is not `v` and three numbers is not counted. Reason: such a tag names no released version, and one like `vendor-1` would otherwise stand above each version and stop every release.

Rejected: a failure at such a tag. Whoever makes a tag for another purpose would stop the releases with it.

Cost: an older version gets no fix of its own. Two pull requests into `main` that are open at once with one version both pass, and the release of the second fails after its merge. The failed run says so, and the next merge brings a higher version.

### One release is made at a time

All runs of the workflow are of one group of concurrency, and a run that goes on is not cancelled. Reason: a second run then looks at the tags after the first one published.

Cost: GitHub keeps one waiting run of a group. Of three merges within the time of one release the second gets none, and its changes are in the release of the third. The spec holds what the workflow sets, and not what GitHub does with a run that waits, because no check of the repository can show that.

### The check of the version is a job of its own

The job `version` of `checks.yml` holds the step alone, under the condition that the base of the pull request is `main`. A test compares its commands with those of the release.

Reason: it needs neither Rust nor the packages, and it tells its result under its own name after a few seconds. The other jobs run in three parts each, and a step there would need a second condition for one part.

Rejected: a script that both workflows call. The step is a few lines, and the test keeps the two alike without a third file.

### `hivemind --version` stays as it is

It prints the version without the commit. Reason: a person has the program of a release, whose tag names the commit, and nothing reads the commit from the program.

Cost: a program that was built from a clone between two releases prints the version of the earlier one.

### Three jobs build and try, and one publishes

One job on macOS builds both halves and the package. A job on each kind of Linux builds one archive. The three take the notices of the libraries from a job before them. The job that publishes needs these four and is the only one that may write to the repository.

Reason: each program is started on the system and the processor that it is for before a person can get it, and a build that fails leaves no release. What is started is what a person gets: the program of the archive on Linux, and the program that the package installed on macOS, there as a program of arm64 and as one of x86-64. `gh release create` with files makes a draft, adds the files and publishes it then.

The tests are not run again. Reason: the check of the pull request ran them on what the merge gives. Cost: on Linux with arm64 and on macOS with x86-64 the programs are started, and no test of the repository runs there.

The jobs run on `macos-26`, `ubuntu-24.04` and `ubuntu-24.04-arm`. Reason: the repository names each runner by its release, and the first two are those that the tests run on. A program for Linux can need the C library of the system that built it, so a newer runner would raise what a computer needs.

Rejected: `ubuntu-latest`, which becomes a newer system without a change in the repository. Building for Linux on arm64 from x86-64, which needs a linker and a compiler of C for it and cannot start what it built. A trial of the published files in a fifth job: when it fails, the release is out already.

### A pull request that changes the installers makes and tries them

The workflow `installers.yml` holds the jobs of the release without the look at the version and without the publishing. It runs for a pull request that changes a file of `release/`, one of the two workflows, `Cargo.toml` or `Cargo.lock`. A test compares its jobs with those of the release.

Reason: a fault in the building or in the installation is then found before the merge, and not in the run of the release. A pull request that raises the version always starts it.

Rejected:

- These jobs for each pull request. They build the program four times, for changes that touch none of the files.
- One workflow that both call. The check of the workflows refuses a job without a runner of its own, which a job that calls a workflow is.
- The installation in the run of the release alone. A fault of the package would show only after the merge into `main`.

Cost: the jobs stand in two files, and a change of one is written into the other. A change of the code of the program alone does not start them.

### The licences of the libraries go with the program

A release, each archive and the package hold `THIRD-PARTY-NOTICES.txt`, with the licence and its text for each library that the program links.

Reason: the licences of these libraries, such as ISC, BSD-3-Clause and MIT, ask that their notices go with a copy of the program in binary form.

Rejected: a release without them.

The standard library of Rust is in the file, because it is linked too. A library that writes code while the program is built, such as `serde_derive`, is not, because its own code is not in the program. Where a package holds no file of a licence, the repository keeps the text for that version. Without one the notices are not written, and the release stops.

Cost: a change that brings such a library, or raises its version, brings the text too.

### A pull request writes the notices too

The job `linux` of `checks.yml` runs the command of the release that writes the notices, for each pull request and as a step of its own.

Reason: a library without a text would otherwise pass the checks and stop the release after the merge into `main`. The job has Node and Rust already.

Rejected:

- The step for a pull request into `main` alone. The one who brought the library would hear of it only at the release.
- The test that writes the notices alone. The step fails under the name of what is missing, and is the command of the release itself.

### One file holds the libraries of both systems

It is written once, and each library in it names the systems whose program holds it.

Reason: 53 of the 65 libraries are in both. The file in a release, in each archive and in the package then has the same bytes and one name, and a person who reads it in the release needs not know which one belongs to their system.

Rejected: a file for each system. The release would list two names for it, and most of their text would be the same.

Cost: the file on a computer also names the few libraries of the other system, with the word that says so.

### The notices are in `share/doc/hivemind` beside the folder of the program

The package puts them into `/usr/local/share/doc/hivemind`, and the install script into `~/.local/share/doc/hivemind`.

Reason: `share/doc/<name>` is where programs under `/usr/local` keep what a person reads, the folder is of `hivemind` alone, so nothing of others is replaced, and the same path below `/usr/local` and `~/.local` is one thing to remember.

Rejected:

- Beside the program in `bin`. That folder is in `PATH` and holds programs of others, and the name of the file says nothing of `hivemind`.
- `~/.hivemind`, which holds the settings and the key of a person. The package installs for the computer and knows no person.
- `/Library/Application Support/hivemind` on macOS, a second kind of place for one file.
- The notices in the archive and the package alone. The script and the installer leave neither on the computer, and the program would lie there without them.

Cost: the program is taken away in two places, and the README gives the line for both.

### The package brings the program beside its last step, and that step puts it in place

The package has no files of its own to lay. It holds the program and the notices next to the script `postinstall`. That script makes `/usr/local/bin` and the folders of the notices when they are not there and changes none that is there, `/usr/local` among them. A link to a folder counts as that folder. The script copies each file to a new name in its folder, gives it to root, the program with the mode 755 and the notices with 644, and renames it. It puts the notices in place before the program, and looks before both whether a folder stands at the place of the program.

Reason: a package that lays `/usr/local/bin/hivemind` itself names the folder too, with root as its owner, and is marked to overwrite permissions. On a Mac with Intel the folder can be that of Homebrew and belong to the user. With a step of our own a folder is only made when it is missing, and each replacement is one rename.

Rejected:

- A package that lays the file. macOS would keep a list of what it laid. What macOS then does to the owner of a folder that is there was not tried, because the trial would need the rights of root.
- A folder of its own under `/Library/Application Support` with a link in `/usr/local/bin`. It is worth its two places for a program that updates itself with the rights of root. `hivemind` does not.
- An archive for macOS beside the package. A person would choose the place, and the hook would name a path that the next version may not have.

Cost: `pkgutil` keeps no list of the program, so the README gives the line that deletes it with its notices. The screens of the installer show no output of the step: when it fails, they say that the installation failed, and the reason is in `/var/log/install.log`.

The package is wrapped with `productbuild` and a file `Distribution` that names both processors in `hostArchitectures`. Reason: without it macOS runs the step as a program for Intel, and asks for Rosetta on a Mac with Apple silicon that does not have it.

### The program for macOS needs macOS 11.0

Both halves are built with `MACOSX_DEPLOYMENT_TARGET=11.0`, and a script of `installation-check` in the file `Distribution` refuses an older macOS with a message that names the version. The README names it too.

Reason: 11.0 is the oldest macOS that this release of Rust builds for on Apple silicon. One version for both halves is one sentence for a person. Without the check the package would put a program in place that does not start, over one that did.

Rejected:

- 10.12 for the half for x86-64, which the release of Rust allows. The check and the README would then name two versions.
- `allowed-os-versions` in the file `Distribution`. The command `installer` then says that the volume is disabled, and does not name the version.
- macOS 26, on which the program is tried. It would refuse computers on which nothing is known to fail.

Cost: between 11.0 and 26 nothing tried the program. A later release of Rust can raise the oldest version, and the number is then changed in the workflow, in `distribution.xml` and in the README.

### The joined program is signed ad hoc

`codesign --force --sign -` runs after `lipo`. Reason: the half for x86-64 leaves the linker without a signature, and `codesign` then calls the whole file unsigned. With the signature the whole file can be checked, and each half is what the build made.

### The files carry no signature of Apple and no notarization

Reason: both need a paid membership and a certificate that the workflow would have to hold as a secret. The way of the README does not need them: `curl` sets no `com.apple.quarantine`, and what `installer` puts in place carries none. A signature can be added to a later release without a change of a name or a place.

Cost: macOS does not open a package that a browser downloaded until the person allows it in the System Settings, under Privacy & Security, with Open Anyway. The README says so before the person meets it.

Rejected: leaving the package out until it is signed. The person would go on building the program.

### On Linux the program is in `~/.local/bin`

Reason: `hivemind` belongs to one person. Its settings are in `~/.hivemind` and its hook is in the settings of that person's Claude Code. A script from the web then runs without the rights of an administrator, and the place is the same for each version.

Rejected:

- `/usr/local/bin`, as on macOS. It needs `sudo` for the script. On macOS the installer asks for these rights itself, and a folder of the home is not in the `PATH` of a shell there.
- A folder that the person names. The hook and the next update would have to know it.

Cost: two people who share a computer each install it. Where the folder is not in `PATH`, the script says so and changes no file of the shell.

### The install script is a file of the release and installs that release

The script in the repository holds `@VERSION@` where the version stands, and the job that publishes writes the version there. The script takes the archive and `SHA256SUMS` from `releases/download/v<version>`.

Reason: `releases/latest/download/install.sh` is then the newest script with the newest program, and `releases/download/v0.1.0/install.sh` installs `0.1.0`. A release that comes out while the script runs cannot mix the files of two versions.

Rejected:

- A script that always takes the latest files. The script of an older release would install a newer one.
- The version as an argument. The address says it already.
- The script at an address of the repository, such as the file on `main`. It could be newer or older than the files that it takes.

Cost: `release/install.sh` cannot be run from a clone as it is.

The README saves the script as a file and starts it after the download ended with 0, in place of a pipe into `sh`. Reason: when the download fails or breaks off, nothing runs, and a person can read the script first.

### The script starts the program once before it puts it in place

It unpacks the archive into a hidden folder in `~/.local/bin`, starts the program there with `--version`, compares the version, and copies the notices under a hidden name into the folder of their place. Then it renames the notices, and after them the program.

Reason: the program needs the C library of Ubuntu 24.04 or a newer one, and a computer with an older one would otherwise lose the program that it had. The folder of the place is used because the folder for temporary files can forbid to start programs, and because a rename within one file system is whole. Each folder is written to before the first rename, so one that cannot be written leaves the earlier program with its own notices.

The script names the C library only when the start named it, and prints what the start printed in each case. Reason: a start can fail for another cause, and a wrong cause sends the person the wrong way.

Rejected: the folder for temporary files for the try. Where that folder forbids to start programs, the script would refuse a program that runs at its place.

Cost: a script that is killed can leave the hidden folder and the hidden file.

### An installation replaces a newer version too

Reason: whoever takes the files of an older release asks for that release, and it is the way back from a release with a fault. The package and the script behave alike.

Rejected: a refusal. The person would have to delete the program first to go back.

Cost: a person who kept an old package and opens it gets the old version. The script prints the version that it installed, and `hivemind --version` prints it on each system.

### The README gives the line for a hook of another build

A hook that a build in another folder added goes on naming that build, and no installation changes it. The README says so and gives `/usr/local/bin/hivemind hook add` for macOS and `~/.local/bin/hivemind hook add` for Linux.

Reason: `hivemind hook add` replaces a hook of `hivemind` that stands there, and writes the path by which it was called. With the full path it is the installed program, also where the shell finds the other build first.

Rejected: a change of the hook by the installation. The package installs for the computer and knows no person, and the script would change the settings of another program without being asked.

Cost: a person who does not read the section goes on with the earlier build in the hook.

### The program is deleted only after the hook is out

The README joins `hivemind hook remove` and the line that deletes with `&&`.

Reason: a hook that stays without its program fails at the start of each session of Claude Code. `hivemind hook remove` ends with 1 where the settings cannot be read or written, and says why.

Rejected: two lines that each run. The second would delete the program with which the person could take the hook out.

### The programs for Linux need the C library of the system

Reason: the tests of the repository run against that library, so the released program is of the kind that was tested. The README and the script name the limit.

Rejected for now: a program that carries its C library. It would run on each Linux, and no test of the repository runs with it. The archives can hold such a program later under the same names.

Rejected: building on an older Ubuntu, whose runner GitHub takes away earlier.

### The package and the archives have two names

`hivemind-<version>-macos.pkg` and `hivemind-macos.pkg` hold the same bytes, and so do the two names of each archive. `install.sh`, `THIRD-PARTY-NOTICES.txt` and `SHA256SUMS` have one name.

Reason: the name without the version gives an address that does not change, `releases/latest/download/<name>`. The name with the version tells a person which version a file in their folder is. The script and the checksums are read at once and not kept, and a version in their names would give nothing that their address does not say. The notices have the one name that they have in the archives and on a computer.

Rejected: the name without the version alone, with which two downloaded packages cannot be told apart. `darwin` in the name of the package, which a person who looks for macOS does not search for.

Cost: a release lists nine files for six things.

### Checksums and no signature of our own

Reason: a file that lost a byte on its way is not installed. A signature that shows an exchanged release needs a key that the workflow holds and a public half that a person got on another way.

Cost: whoever can change a release can change `SHA256SUMS` with it. The workflow never replaces a file of a release, since its one step that writes fails where the tag is there. Somebody with the right to write to the repository can still change a release by hand, and GitHub holds that back with a setting and not with a file.

## Details

### The files in the repository

| File | What it does |
| --- | --- |
| `.github/workflows/release.yml` | The jobs `look`, `notices`, `macos`, `linux-arm64`, `linux-amd64` and `publish` |
| `.github/workflows/installers.yml` | The same jobs for a pull request, without the look at the version, and with `files` in the place of `publish` |
| `release/notices-of-the-libraries.ts` | Writes `THIRD-PARTY-NOTICES.txt` from what `cargo` names for the four programs, with Node |
| `release/licences/` | The texts that the repository keeps, a folder for each library with its version: the standard library of Rust with the libraries in it, `objc2-core-foundation` and `objc2-io-kit` |
| `release/install.sh` | The install script with `@VERSION@`, for `/bin/sh`, with `curl`, `tar` and `sha256sum` |
| `release/macos/build-pkg.sh` | Takes the two programs, the notices, the version and a folder; joins and signs the programs, and packs them with the notices into `hivemind-macos.pkg` |
| `release/macos/try-pkg.sh` | Installs the package over what a Mac can hold and compares what is there after it. It runs on a runner of GitHub alone |
| `release/macos/postinstall` | The last step of the package |
| `release/macos/distribution.xml` | The title, the two processors, the whole computer as the one target, and the check that refuses a macOS older than 11.0 |

### The jobs of the release

| Job | Runner | What it does |
| --- | --- | --- |
| `look` | `ubuntu-24.04` | Fails when the version is not new. Gives the version, and `RUST_RELEASE` and `NODE_RELEASE`, which it reads from `checks.yml` |
| `notices` | `ubuntu-24.04` | Writes `THIRD-PARTY-NOTICES.txt`, which needs no build |
| `macos` | `macos-26` | Installs Rosetta, builds for `aarch64-apple-darwin` and `x86_64-apple-darwin` with `MACOSX_DEPLOYMENT_TARGET=11.0`, makes the package, runs `try-pkg.sh` on it, marks it as a download, installs it, and starts the installed program with `arch -arm64` and `arch -x86_64` |
| `linux-arm64` | `ubuntu-24.04-arm` | Builds, packs the program with the notices, unpacks the archive, and starts the program of it with `--version` |
| `linux-amd64` | `ubuntu-24.04` | The same |
| `publish` | `ubuntu-24.04` | Takes the package, the two archives and the notices, writes `install.sh` with the version, copies the package and each archive to its second name, writes `SHA256SUMS` over the eight, and makes the release |

`publish` alone has `contents: write`, and gives `GH_TOKEN` to its last step alone. The identifier of the package is `com.github.pleand-inc.hivemind`.

On the Mac of the trials `pkgbuild` packs a file `._<name>` beside each of the three files of the package, also with `COPYFILE_DISABLE=1`, for the attribute `com.apple.provenance` of that file. `postinstall` copies the bytes of the program and of the notices alone, so none of these files comes to a place on the computer.

### The checks of a pull request

The new tests are two modules of `crates/hivemind/tests/specs`, `releases` and `installing_the_program`. Both names go into `TESTS_1` of `checks.yml`, because a test that is in no part fails the check.

The step that writes the notices stands in the job `linux`, in its first part, as the checks of the specs, the comments and the workflows do.

The jobs of `installers.yml` run for the files that the decision on them names.

## How it is checked

| What | How |
| --- | --- |
| The scenarios that read a workflow, a file of `release/` or `README.md` | Tests that read the file |
| The step that looks at the version | A test takes its commands out of the workflow and runs them with a `git` of its own in `PATH` |
| The notices of the libraries | A test writes them for the repository as it is and compares them with `cargo tree`. Others use a small workspace of their own whose library holds no file of a licence |
| The install script | Tests on both systems, with a `curl`, a `uname` and a `sudo` of their own in `PATH` and an archive that the test packs. The `curl` writes down each address, and the `sudo` fails |
| The package without an installation | Tests on macOS alone, which make it from two small programs and read it with `pkgutil --expand` |
| The check for an older macOS | A test takes the script of `installation-check` out of `distribution.xml` and runs it with Node and a version of macOS of its own. Another compares the oldest macOS in `release.yml`, in `distribution.xml` and in the README |
| The oldest macOS of each half | A step of the job `macos`, with `vtool` |
| The package with an installation, over an earlier or a newer one, over a folder of a user and over a link to a folder | `try-pkg.sh` in the job `macos`, in a pull request and before the release is made. The steps need the rights of root, which a test of the repository does not have |
| `/usr/local` in the scenario "A folder of a user" | A test runs `postinstall` for a folder of its own in place of the volume, with a `chown` of its own in `PATH` that writes down each path |
| The lines of the README that fail: a download, a checksum and a hook that cannot be taken out | Tests that take the lines out of the README and run them with a `curl`, a `sudo` and an `installer` of their own in `PATH` |
| The lines of the README for the hook and for the taking away | The lines for Linux in tests with a home folder of their own, those for macOS in `try-pkg.sh` |
| What a release holds, its addresses, and the lines of the README that install | By hand after a release, on a Mac and on Linux with each processor |

`/usr/local/bin` of the runner for macOS belongs to its user with the mode 775. For the scenario "A folder of a user" the job gives the two folders of the notices the same owner and mode, and `/usr/local` too where macOS allows it.

## Design levels

The unit touches the levels code, architecture and content. Its content is what the install script, the notices and the README say, in English as the program does.

| Question | Decision | Scenario |
| --- | --- | --- |
| Is the responsibility of a function or module clear? | One file packs, one step of the package puts in place, one script installs on Linux, and the workflow alone publishes | "What makes the tag", "Each processor" |
| Are responsibilities with different reasons to change mixed? | How a package is made is in `release/macos`, and when a release comes out is in the workflow. The job calls the script and knows nothing of the step | "What the publishing waits for" |
| Are external values kept apart from internal assumptions? | The version, the tags, the system of the computer and each download come from outside, and each is looked at before it is used | "A version that is not new", "A tag of another form", "An older macOS", "Another system and another processor", "What cannot be used" |
| Does each function's success also hold on the combined path? | The package is installed and its program started before it is published, and the script is tested from the download to the place | "Where each program is tried", "Both processors", "The version of each program", "Each processor" |
| Who owns each piece of data and each rule? | `Cargo.toml` owns the version, `RUST_RELEASE` of `checks.yml` the compiler, and the tag of a release which versions are taken. `Cargo.lock` owns which libraries are in the program, and each library its licence. A folder under `/usr/local` belongs to whoever owned it before | "The build of each program", "The libraries of each system", "A folder of a user" |
| Do dependencies point in the intended direction? | The program knows nothing of its installation. The workflow reads the program's version, and the script knows one release | "The script in a release" |
| What is compatible and what changed? | Nothing of the program changes. The place stays over updates, so a hook goes on to fit. A person who built the program elsewhere gives `hivemind hook add` once more after the first installation, with the full path of the installed program | "The hook after an update", "The line on each system" |
| How far does a partial failure reach? | A job that fails leaves no release. A try that fails leaves the earlier program with its notices. A hook that cannot be taken out leaves the program | "A build that fails for one system", "What cannot be used", "A folder that cannot be written", "A hook that cannot be taken out" |
| Does a later step put right, in silence, what the product itself sent unfinished? | No. A wrong version, a library without a text of its licence, a wrong archive and a folder at the place are refused with a message | "A version that is not new", "A text of another version", "A folder of that name" |
| Does a message say what happened and what the person can do? | The script names what it met, and what helps: the package on macOS, the C library where the start named it, a folder at the place, and the folder that is not in `PATH`. The package names the macOS that it needs | "macOS", "An older C library", "A program that does not start for another reason", "A folder of that name", "The folder is not in `PATH`", "An older macOS" |

## What the first release needs beyond this unit

- `main` holds no program yet. The release of `develop` into `main` carries the whole program, all that `develop` has over `main`, and not this unit alone. Each unit that it carries is read for what was held back until a release.
- The version `0.1.0` of `Cargo.toml` is new, since no tag is there, so the first release needs no raised version.
- The release and its tag are public from that merge on, and a revert does not take them back.
- That run makes a release for the first time, with the step of `publish` that no pull request can try. When a job fails, no release is there, and the repair comes into `main` with the same version.
- After it, the steps by hand of "How it is checked" are done, and a package that a browser downloaded is opened once in the Finder, so that the README is compared with what macOS shows.

## Risks

- What the step that makes the release does is seen for the first time after the merge into `main`. The files are built and tried before it.
- A new version of macOS can change where Open Anyway stands. The README then says something that is no longer so.
- A person who downloads with a browser and does not read the README meets the block without an explanation.
- A companion of an open session goes on with the earlier program until its session ends, as before this unit.

## Not verified

| What is not known | What shows it |
| --- | --- |
| Whether aws-lc builds for x86-64 on a Mac with arm64, and on Linux with arm64 | The jobs of `installers.yml` in the pull request |
| Whether Rosetta can be installed on the runner `macos-26` | The job `macos` of `installers.yml` in the pull request |
| Which words macOS shows for a package that a browser downloaded, and that Open Anyway opens a package as it opens an app. The steps were read on the pages of Apple for an app | A download with a browser on a Mac, after the first release |
| Which older Linux the program starts on, and with which release of the C library | `sh install.sh` there |
| Whether the program runs on macOS 11.0 and on each one up to 26. It is built for 11.0 and started on macOS 26 before a release | An installation on an older Mac |
| Whether the installer of an older macOS shows the message of the check as macOS 27.2.1 does | The package on a macOS older than 11.0 |
| Whether macOS lets anyone give `/usr/local` itself to a user. That folder is of root on the Mac of the trials, and to try a change needs the rights of root | The job `macos` of `installers.yml` in the pull request |
| The program on a Mac with an Intel processor. The job starts that half under Rosetta | An installation there |

## Domains read

Of the notes of the team that are kept outside this repository: `macos-app-windows` (signatures and notarization), `launchd-agents` (the replacing of a program that runs, signatures and quarantine), `https-clients-in-rust` (aws-lc and its compiler) and `command-line-interfaces` (installing). They hold nothing on packages of macOS, so `pkgbuild` was tried as the context says.

## Scenario review

Searched: 27 requirements with 55 scenarios, 12 with 23 in `releases` and 15 with 32 in `installing-the-program`. The run returned 109 clauses, 18 of them not shown (11 with no scenario, 7 in part), and 17 behaviors.

Ended: 2026-12-29T11:24:15Z

Cut:

- Nothing was split and nothing was taken out: each requirement states one behavior.
- Written before the search, when the licence texts of the libraries joined the unit: in `releases` the requirements "The notices name each library in the program with its licence" and "A library without a text of its licence holds the release back"; in `installing-the-program` the requirements "An installation puts the notices of the libraries on the computer" and "The readme says where the notices of the libraries are". The requirements that count the files of a release, of an archive and of `SHA256SUMS`, and the one on what the package leaves as it is, were reworded for the new file.
- `releases`, "Only a new version is released" was split before the search: the sentences on two runs of the workflow became "One release is made at a time".

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The workflow looks at the version before it builds | | "What waits for the look at the version" |
| A version that is not new changes no release and no tag | | "A version that is not new" |
| A tag such as `vendor-1` stops the release of every version | "A tag of another form, such as `vendor-1`, is not counted" | "A tag of another form" |
| A run that waits gives way, its version is not released, and the later release holds its changes | | The three clauses left the requirement, which holds what the workflow sets. "What it costs" of the proposal says them |
| What was built fails where it is tried | | "Where each program is tried" |
| The package is tried on one processor | "by the start of the installed program as a program of arm64 and as one of x86-64" | "Where each program is tried" |
| A pull request whose base is changed to `main` is looked at with its next commit | | "What starts the check" |
| The program of an archive is for the processor of its name | "for the processor that the name of the archive tells" | "What an archive holds" |
| No release is made without the notices | | "What waits for the notices" |
| A pull request brings a library without a text, passes, and the release fails after the merge | "A pull request shows a library without a text of its licence" | "The step that writes the notices" |
| The programs for Linux are built on a newer runner | "The programs for Linux are built on the runners `ubuntu-24.04` and `ubuntu-24.04-arm`" | "The build of each program" |
| Five names without a version, and each name with one | | "A newer release came out", "The files of an earlier release" |
| The package puts the program on a macOS that is too old for it | "The package refuses a macOS older than 11.0" | "The oldest macOS of each half", "An older macOS", "What the section says" |
| `/usr/local` of a user is given to root | "When `/usr/local`, `/usr/local/bin`, `/usr/local/share` or `/usr/local/share/doc` is there" | "A folder of a user" |
| `/usr/local/bin` is a link to a folder, and the package replaces it | "the link stays" | "A link to a folder" |
| The notices cannot be written, and the new program stands beside the old ones | "when the folder of the program or that of the notices cannot be made or written" | "A folder that cannot be written" |
| The script asks for no rights of an administrator | | "No rights of an administrator" |
| On macOS the script names what it found | | "macOS" |
| An archive that cannot be unpacked, a download that breaks off, and the words that tell the causes apart | | "What cannot be used" |
| The folder for temporary files starts no program, and the script names the C library as the cause | "in a folder beside the place of the program", "it names the C library when the start named it, and in no other case" | "The folder of the try", "A program that does not start for another reason", "An older C library" |
| One rename, and a whole program at each moment | | "The steps of the replacement" |
| The hook names a build in another folder, and nothing says so | "The readme says how a hook of another build comes to name the installed program" | "The line on each system", "The words on the hook" |
| An older release is installed over a newer one, and nothing says whether it may | It is allowed: "whether its version is the lower or the higher one" | "An older release over a newer one" |
| A folder stands at the place, and the script does not say so | "The install script says that a folder stands there and names it" | "A folder of that name" |
| A download that fails, for macOS | | "A download that fails" |
| The lines for Linux run a script whose download failed or broke off | "start it only after its download ended with 0" | "A download that fails" |
| The readme names `~/.hivemind` as the folder that stays | | "The words on the folder that stays" |
| `hivemind hook remove` fails, and the program is deleted | "That line runs only when `hivemind hook remove` ended with 0" | "A hook that cannot be taken out" |

Asked:

- none

Dropped:

- The version of a push that waited while a later push came gets no release: "What it costs" of the proposal allows it.
- The tests fail for the commit that was pushed to `main`, and it is released: a commit reaches `main` through a pull request whose checks passed, and "Not in this change" of the proposal says that the release does not run the tests.
- Two pull requests into `main` with the same version are open at once: `develop` alone is merged into `main`, so there is one at a time, and "Only a new version is released" rules the second release out.

Not searched: what this writing added.

- `releases`, requirement: "A pull request shows a library without a text of its licence".
- `releases`, sentences: the one on a tag of another form in "Only a new version is released", those on where an archive and the package are tried in "A release is made only when each of its programs was built and tried", the processor of an archive in "A release holds the files for macOS and for Linux", the one on the runners in "The programs of a release are built from the lock file and tell its version", and "A run of it that goes to its end publishes one release" in "A commit that reaches `main` is released under its version".
- `releases`, scenarios: "A tag of another form", "What waits for the look at the version", "Where each program is tried", "What starts the check", "What waits for the notices", "The step that writes the notices", "The files of an earlier release", and the new words of "A push to `main` with a new version", "A version that is not new", "What an archive holds", "The build of each program" and "A newer release came out".
- `installing-the-program`, requirements: "The package refuses a macOS older than 11.0" and "The readme says how a hook of another build comes to name the installed program".
- `installing-the-program`, sentences: `/usr/local` and the link to a folder in "The package leaves the folders and the other files in them as they are", the folder of the try, the folder that cannot be written and the naming of the C library in "The install script puts no program in place that it did not check", the lower and the higher version in "An installation over an earlier one replaces the program at its place", the one on what the script says in "A folder at the place of the program is left alone", those on what was not downloaded whole and on macOS 11.0 in "The readme gives the lines that install the newest release", and the one on when the line runs in "The readme says how the program is taken away".
- `installing-the-program`, scenarios: "The oldest macOS of each half", "An older macOS", "A link to a folder", "No rights of an administrator", "A folder that cannot be written", "The folder of the try", "A program that does not start for another reason", "The steps of the replacement", "An older release over a newer one", "A download that fails", "The line on each system", "The words on the hook", "A hook that cannot be taken out", "The words on the folder that stays", and the new words of "A folder of a user", "macOS", "What cannot be used", "An older C library" and "A folder of that name".
