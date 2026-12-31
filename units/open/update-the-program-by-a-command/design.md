# Design

## Context

- `units/filed/2026-12-29-release-with-installers/design.md` has the package, the install script, and why neither carries a signature of Apple. It left a command that updates the program out.
- `release/install.sh` runs on Linux alone and puts the program as a file at `~/.local/bin/hivemind`. The package puts it at `/usr/local/bin/hivemind`, which needs the rights of root.
- The releases `0.1.0` to `0.4.0` are there, each with the package and without an archive for macOS.
- `hivemind hook add` writes a link as the link into the settings of Claude Code, so that an update that changes the link reaches the hook. The spec `hook-of-claude-code` says so.
- The spec `asking-while-a-session-is-open` holds that a companion goes on with the program that it began with, and that a round takes no work while no file is at the path from which the companion was started.
- Tried on macOS 27.2.1 on 2026-12-31: `mv` of a folder into a folder that holds one of that name with a file in it ends with 1 and leaves both as they are. `mv -f` of a link onto a link to a file, and onto a file, puts the link there and leaves what the earlier link named. `ln -s` where a link stands ends with 1 and leaves the earlier one. These were not tried on Linux.
- That Mac has `shasum`, `sha256sum`, `lockf` and no `flock`. Which of them macOS 11.0 has was not looked up.

The levels are the architecture level, for who installs and who only starts it, the code level, and content, for what the script, the command and the README say.

## How a running program starts itself again

The lines are those of the commit `f9c8794`.

| What | Where | What follows |
| --- | --- | --- |
| The path is that by which the program was called: the first word, looked for in `PATH` when it holds no `/`, made absolute and not resolved | `crates/hivemind/src/own_path.rs:33`, `:48` to `:55` | Called by the place, the program knows itself as `~/.local/bin/hivemind`, and not as a folder of a version |
| The hook gets that path | `main.rs:186`, `hook_in_the_settings.rs:60` | The hook names the link |
| The hook starts the companion by it | `main.rs:373`, `companion.rs:59`, `detached.rs:137` | A new companion is of the version in use |
| The companion reads its path once, when it begins, and keeps it | `main.rs:496`, `:503` | It keeps the link |
| Each round looks whether a file is at that path, and takes no work when none is | `round.rs:97` | The link leads to the version in use, so a file is there also after the version of the companion was deleted |
| A round starts the agent with a text and with hooks that name that path, and starts the watcher by it | `agent.rs:138`, `hooks_of_a_session.rs:67`, `take.rs:397` | The session of a work and its watcher get the version in use |
| The watcher starts no `hivemind` | `watcher.rs:78` | Nothing |

A process whose file was deleted goes on, because the system keeps the file until the process ends. No line of these files reads the program again while it runs. A trial on macOS 27.2.1 on 2026-12-31 with a small program that finds its path as `own_path.rs` does showed both: called by the link it went on after its version was deleted, found a file at its path and started the next version by it. Called by the path of its version it went on too, found no file at its path, and could start nothing.

So a version can be deleted while it runs, and no code of these files changes. The unit adds the requirement "A program that runs outlives the folder of its version" and its scenario, so that a later change of `own_path.rs` that resolves the link fails a test.

Two limits remain:

- A person who calls a program by the path of its version, such as `~/.local/share/hivemind/versions/0.5.0/hivemind hook add`, gets a hook that breaks when that version is deleted. No text of the script and of the README gives such a path to call.
- When the first word names no program that is there, `own_path.rs:54` asks the system for the path. On Linux the system gives the file and not the link. No start of `hivemind` by itself, by the hook or by a shell was found that gives such a word.

## Decisions

### Each version has a folder, and the place is a link to one of them

`~/.local/share/hivemind/versions/<version>/` holds `hivemind` and `THIRD-PARTY-NOTICES.txt`. `~/.local/bin/hivemind` is a symbolic link to the program of one version, by its full path.

Reason: the place stays the same for the hook and the shell, a change of the version is one rename, and the version before can stay. A version lies with its own notices, so the two cannot differ.

Rejected:

- A file at the place, as before, with the earlier program beside it under another name. The way back is then a copy over the place, and the notices of two versions need names too.
- `~/.hivemind`, which holds the settings, the key and the records, and stays when the program is taken away.

Cost: a person who looks at the place finds a link.

### The package for macOS goes, and one script installs on both systems

Reason: `hivemind` belongs to one person, with its settings and its hook in the home folder. In the home folder no installation needs the rights of an administrator, and the installer with its window is what a person met at each version. One script is one text to test and to read.

Rejected:

- The package beside the archive. A Mac could then have two programs that both are up to date, and the hook names one of them.
- A second script for macOS. Its steps are those of the first.

Cost: `~/.local/bin` is not in `PATH` on a new Mac, so the script gives the line that puts it there. The filed design named that against a place in the home folder. A person with the package has the steps of "A Mac with the package is told two lines".

### `hivemind update` runs the install script and does nothing of an installation itself

It downloads the `install.sh` of the release with `curl`, whole, and gives it to `sh` on its standard input. The text is in the memory of the command and in no file. The output of the script is the output of the command.

Reason: a release can lay its files in another way than the one before it, and its own script knows how. The script says already what happened in each case.

Rejected:

- An installation in Rust. The first installation needs the script in any case, and the two would have to agree.
- The download with the HTTP client of the program. The script needs `curl` for the archive, and two clients can differ in the proxy and in the certificates that they take.
- A file for the script in the folder for temporary files. A command that is stopped would leave it.

Cost: `hivemind update` needs `curl`, as the script does.

### For a version on the computer the command runs the script that it carries

The program holds the text of `release/install.sh` of its own release. For a version whose folder is there the command writes that version in the place of `@VERSION@` and runs the text.

Reason: the way back downloads nothing, and the change of the link stays in one implementation. The way back is wanted when something is wrong, and the network can be what is wrong.

Rejected:

- The `install.sh` of that release from the network. The way back would need a download of the script.
- The script in the folder of each version. The folder holds the program and the notices alone, and a script there could be changed or missing.
- The change of the link in Rust. It is a second implementation of the mark, the check of the version and the rename.

Cost: a version on the computer is put in use by the script of the version that runs, and not by its own.

### A version on the computer counts only when it is whole

The script starts its program with `--version` and looks for its notices. A version that is not whole is downloaded, and its two files are each replaced with a rename. A folder of a version that was not there is moved into `versions` as a whole.

Reason: a folder that somebody changed or that a full disk cut short would otherwise come into use without a word. With a rename for each file the program at the place stays there while its version is put right.

Rejected: the checksum of the archive for a version on the computer. The archive is not there, and the checksums are on the network.

### The version before stays, and no other

Which one was in use before is what the link named after the script made its mark, because until then another installation can change the link. The script deletes after the rename of the link. It deletes nothing when the version in use did not change.

Reason: the way back leads to the version that a person knows to work. By the order of use and not by the number, it is the right one also after a way back.

Rejected:

- Each version stays. The folder grows by a program with each release.
- The two highest stay. After a way back from `0.6.0` to `0.5.0` and an update to `0.7.0`, the version that worked would be deleted.

A version that runs can be deleted, as the section above says. A version that cannot be deleted does not fail the installation, because the new one is in use then. The next one tries again.

### One installation runs at a time, and the second one is refused

The script makes the link `~/.local/share/hivemind/installing`, whose text holds the number of its process, before it asks for a download, and removes it at its end. A script that finds the link looks whether that process is there. When it is, the script ends. When it is not, it takes the link away and goes on, and deletes what the ended one left.

Reason: without it, one installation could delete the folder of a version that the other one is about to link. The making of a link fails when one is there, on both systems, and the link holds the number from its first moment.

Rejected:

- `flock` or `lockf`. The Mac of the trials has no `flock`, and `lockf` is not a program of each Linux.
- A lock that `hivemind update` takes. The lines of the README run the script without it.
- To wait for the first one. A person who sees a command wait does not see why.

Cost: when the computer lost its power during an installation and the number belongs to another process of the person now, the next one is refused. The message names the link and says when it can be deleted. Two installations that find such a link of an ended one in the same moment can both go on.

### The script refuses a macOS older than 11.0

It reads `sw_vers -productVersion`. Reason: the package refused it, and both halves are built for 11.0. The start with `--version` alone would say what the system prints, and not which macOS is needed.

### `hivemind update` refuses on a Mac the releases up to `0.4.0`

Reason: their `install.sh` says that it is for Linux and names the package, which is what this unit leaves. The command says before a download what is so.

Rejected: a refusal on Linux too. The way back from the first release with this layout leads to `0.4.0`, and there it works.

Cost: `0.4.0` stands in the program as the last release without an archive. When a release without this unit comes out after `0.4.0`, the number is raised in the program, in the specs and in the README before this unit goes out.

### A Mac with the package is told two lines

After an installation the script looks for `/usr/local/bin/hivemind` and gives the line for the hook and the line that deletes the old program. It runs neither.

Reason: the first line changes the settings of another program, and a person who never added the hook would turn the taking on with it. The second needs a password. The sessions that began before go on calling the old program: the hooks and the text of the session of a work name it (`agent.rs:138`, `hooks_of_a_session.rs:67`), so without it such a session could not tell its end, and a companion of it takes no work (`round.rs:97`). So the second line comes with the words that it waits until those sessions are closed.

Rejected:

- One line with both, joined with `&&`. It would delete the program under the sessions that are open.
- `sudo` in the script. A script from the web would ask for the password that this unit is to end.
- A link from `/usr/local/bin/hivemind` to the new place. It needs the same password, and leaves a second name that nothing keeps.

Cost: until the person ran them, the shell can find the old program first. The script says so when it does.

### The command is one word

`hivemind update` has no group, unlike `hivemind hook add`. Reason: it acts on the program itself, and the word is the one that a person tries. `command_line.rs:180` and `:181` read two words for each command, so the reading takes one more case.

### Nothing looks for a version by itself

Reason: a program that takes work for a person is not to change under them, and a request to another host at each start would tell that host when a session begins.

Rejected: a line of `hivemind hook show` that a newer version is there. It is the same request.

### The program for macOS stays signed ad hoc and not notarized

The archive changes nothing of that decision of the filed design. The README says that macOS can block a copy that a browser downloaded, in one sentence and without the steps past the block, because no line of the README downloads with a browser.

## Details

### The script

| Step | What it does |
| --- | --- |
| 1 | Looks at the system, the version of macOS and the processor, and at the place for a folder |
| 2 | Ends when the version is in use and whole |
| 3 | Makes the folders and the mark of the running installation, and deletes what an ended one left |
| 4 | Makes the new link under another name in a folder of its own in `~/.local/bin` |
| 5 | When the version is not whole on the computer: downloads, compares, unpacks and starts, in `~/.local/share/hivemind/new`, and puts the two files into the folder of the version |
| 6 | Renames the link onto the place |
| 7 | Deletes the versions but the two, and the notices of the old place on Linux |
| 8 | Says where the program is, how to go back, and what a Mac with the package does |

A failure up to step 6 takes away what the script made, the folder of the version included when it was not there before, and leaves the place. Step 4 comes before the download, so a folder that cannot be written is found first. The names in `~/.local/share/hivemind` can be fixed, because the mark lets one installation write there. The checksum is taken with `shasum --algorithm 256` where `sha256sum` is not there.

### The files in the repository

| File | What becomes of it |
| --- | --- |
| `release/install.sh` | Is rewritten to the steps above |
| `release/macos/build-pkg.sh`, `distribution.xml`, `postinstall`, `try-pkg.sh` | Are deleted |
| `release/macos/build-archive.sh` | Is new: joins and signs the two halves, and packs them with the notices into `hivemind-macos.tar.gz`, without the files `._<name>` that macOS adds for attributes |
| `release/try-archive.sh` | Is new: compares the names and the notices in an archive, installs it with `install.sh` into a home folder made for it, with a `curl` that gives the files of the build, and prints that folder |
| `.github/workflows/release.yml`, `installers.yml` | The job `macos` makes the archive, tries it with `try-archive.sh`, starts the installed program as one of each processor and looks at `minos` and at the signature. The jobs for Linux try theirs with the same script. The steps with `sudo installer` go. The names of the files change in the last job. The job is the same in both files, and a test compares them |
| `.github/workflows/checks.yml` | `TESTS_1` gets `updating_the_program::` |
| `crates/hivemind/src/` | A module for the command, one entry in `command_line.rs` and one in `main.rs` |

`develop` has gone on since the commit that this unit begins at: `8ba58c8` changes `command_line.rs`, `main.rs`, `checks.yml` and `README.md`, and no spec that this unit modifies. It adds `rounds_of_the_checks.rs`, which starts `hivemind check take` by the path that the companion keeps, as `round.rs` does.

## How it is checked

| What | How |
| --- | --- |
| The script | Tests on both systems, as today with a `curl`, a `uname` and a `sudo` of their own in `PATH`, and with a `sw_vers` beside them |
| `/usr/local/bin/hivemind` | The test puts another path in its place in its copy of the script, so that no test reads or needs that folder |
| `hivemind update` | Tests that call the real program with the same `curl`. Its answers for `releases/latest` are added |
| A companion whose version was deleted | A test with the real program in the folder of `0.5.0`, called by the place, and two installations after it |
| The archive for macOS | A test on macOS that makes it from two small programs, unpacks it and reads the halves and the signature. The job `macos` does it with the real program |
| The scenarios that read a workflow, a file of `release/` or `README.md` | Tests that read the file |
| What a release holds, its addresses, the lines of the README, and `hivemind update` between two releases | By hand after a release, with `HOME` as a folder for the trial, on a Mac and on Linux |

`hivemind update` from one release to the next can be tried by hand only after the second release with this layout. After the first one, `hivemind update` says that the version is in use, and on Linux `hivemind update 0.4.0` can be tried with the lines of the README after it.

## Design levels

| Question | Decision | Scenario |
| --- | --- | --- |
| Is the responsibility of a function or module clear? | The script installs. The command chooses which script runs and with which version | "A newer release is there", "The way back without a network" |
| Are external values kept apart from internal assumptions? | The word of the person, the downloads, the system and what lies in the folder of a version are each looked at before they are used | "Words that are no version", "A script that does not arrive", "What cannot be used", "A version that is not whole" |
| Does each function's success also hold on the combined path? | The command is tested through the script to the link | "A newer release is there", "An installation that succeeds and one that fails" |
| Who owns each piece of data and each rule? | The link says which version is in use, and nothing else keeps it. The script of a release owns how that release is laid | "The version in use is damaged", "Such a release on Linux" |
| Do dependencies point in the intended direction? | The program carries the text of the script. The script knows nothing of the program but `--version` | "The way back without a network" |
| What is compatible and what changed? | The place stays on Linux, with a link for a file. On a Mac it moves, and the script and the README give the lines | "The program runs during the update", "The hook after an update", "A Mac with the program of the package" |
| How far does a partial failure reach? | Up to the rename of the link nothing of the version in use changes. After it a failure is said and changes nothing | "What cannot be used", "A folder that cannot be written", "A version that cannot be deleted", "An installation that was killed" |
| Does a later step put right, in silence, what the product itself sent unfinished? | A version that is not whole is downloaded again. It is kept for what happens to the folder from outside, since the script moves only a checked version in | "A version that is not whole", "The version in use is damaged" |
| Does a message say what happened and what the person can do? | Each refusal names what it met. The way back, the line for `PATH`, the lines for a Mac with the package and the mark of a running installation come with what to do | "With and without a version before", "The folder is not in `PATH`", "A Mac with the program of the package", "Two installations at the same time" |

## Risks

- A person deletes the program of the package while a session of a work is open. That session cannot tell its end, and its watcher tells that the session ended.
- A release that is replaced on GitHub is installed by one word. The checksums stand beside the files and do not show it.

## Not verified

| What is not known | What shows it |
| --- | --- |
| The renames and the link of the mark on Linux | The tests of the script in `checks.yml` |
| Whether the program and `install.sh` run on macOS 11.0 and on each one up to 26 | An installation on an older Mac |
| Whether an open session of Claude Code goes on with the hook that it read at its start after `hivemind hook add` changed the settings | A session that is open during the change |
| What macOS does with the archive when a browser downloaded it. The sentence of the README rests on what others report of ad hoc signatures | A download with a browser after the first release |

## Scenario review

37 requirements with 75 scenarios were searched. The run returned 141 clauses, 22 of them not shown or shown in part, and 7 behaviors.

Ended: 2026-12-31T10:01:16Z

Cut:

- Taken out with the package: four requirements of `installing-the-program`, and the scenario "A package that differs from its checksum", whose lines compare nothing any more.
- Kept under its name with another content: "macOS", "No rights of an administrator" and "The notices on macOS".
- Split while writing: the notices of the old place from the notices of the version; the way back into the versions that stay, a version on the computer and the version in use; `hivemind update <version>` into a version that is not on the computer and one that is; both processors and macOS 11.0 as the oldest.
- Written for an alternative without a scenario: "A newer version after a way back", "The version in use is damaged", "A version that cannot be deleted", "An installation that was killed", "A damaged version", "The version in use", "Such a release on Linux" and "Nothing to tell".

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The link names the program by its full path | was there | "Each processor" |
| The unpacked program is started once, and the unpacking is below `~/.local/share/hivemind` | was there | "The folder of the try" |
| The folder of the place cannot be made | was there | "A folder that cannot be written" |
| Each version on the computer stays as it was after a failure | was there | "What cannot be used", "A damaged version that cannot be put right" |
| Nothing of the try stays after a program that does not start | was there | "An older C library", "A program that does not start for another reason" |
| The line for `PATH` belongs into the file that the shell reads, and the script changes no such file | was there | "The folder is not in `PATH`" |
| A whole program stands at the place while the version in use is put right | was there | "The steps of the replacement" |
| The second installation changes nothing, and says that the mark can be deleted | was there | "Two installations at the same time" |
| Who put the program of the package there, for whom the line for the hook is, and that the script runs neither line | was there | "A Mac with the program of the package" |
| `hivemind update` installs in no other way | was there | "What the command does by itself" |
| The message says that the download failed | was there | "A script that does not arrive" |
| What a version is, and that a wrong word changes nothing | was there | "Numbers of more than one digit", "Words that are no version" |
| The releases below `0.4.0`, and that the refusal changes nothing | was there | "A release with the package alone" |
| No other command and no process looks for a version | was there | "Which part of the program knows the releases" |
| A second run on a Mac with the package says nothing of it | "also of one that found its version in use already" | "A Mac with the program of the package" |

Settled by the session that leads the work, because no sentence spoke of it and each can be changed later:

- The lines that take the program away name the place by its full path, so they run where `~/.local/bin` is not in `PATH`: "The lines on each system".
- Notices of the old place that cannot be deleted are named, and the script ends with 0, as with the folder of a version: "Notices that cannot be deleted".
- A program that is a file at the place is no version in use, and nothing of it is kept. To keep it, the script would have to start a program that it did not check to learn its version, for the one step out of the old layout. The proposal names the cost: "A file at the place".
- What an installation leaves that was killed after the change of the link goes with the next one that changes the version: "More than two versions".
- The command writes `install.sh` into no file: "What the command does by itself".
- A release is made only after `install.sh` installed each of its archives, because `hivemind update` runs that script: "Where each program is tried".

Asked: none

Dropped:

- "publishes nothing when the version is not new" of `releases`: "A version that is not new" and "What waits for the look at the version" of the main spec show it.

Not searched: the scenarios and the sentences that this section adds.

## Domains read

Of the notes of the team that are kept outside this repository: `macos-app-windows` (signatures and updates) and `command-line-interfaces` (installing and updating).
