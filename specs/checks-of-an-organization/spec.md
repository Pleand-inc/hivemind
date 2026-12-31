# checks-of-an-organization

## Purpose

States how a computer runs a check that a member of an organization sent: when it asks the server for one, where the code of the check comes from, what the check can reach on the computer, and what the server is told.

A **check** is a command that is run on the code of a repository. The **checkout** of a check is the folder that the key `checks` of the settings names for its organization and its repository. A **part** is a path within the checkout, `.` for the checkout itself, with the commit to run there. The **bundle** holds commits that the sender added, as `git bundle` writes them. The **closed place** is what a check can reach. The settings and the key are those of the spec `settings-of-a-computer`, the companion and the load those of `asking-while-a-session-is-open`, and the rules on the address, the key, the proxy, redirects, the certificate and the 10 seconds those of `requests-to-the-server`, which hold for each request of this spec.

In the scenarios the settings are complete, name in `checks` the repository `engine` of the organization O, `01890a5d-ac96-774b-bcce-b302099a8057`, with a checkout that holds the commit A, a key is set, the server is one that the test starts and answers each `PATCH` with the state that it was told, the person has the file `~/secret`, and C is the check `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e12` of `engine` of O with the one part `.` at A, without a bundle, with 60 as `endsAfterSeconds` and 60 as `heldForSeconds`, unless a scenario says otherwise.

## Requirements

### Requirement: `hivemind check take` asks for one check with `POST /holds`

The command sends `POST /holds` with an object with `kinds`, which is `["check"]`, and `checks`, a list with an object for each entry of the key `checks`, with its `organization` and its `repository`, in their order. The answer is an object with `work`, which is `null` or an object with `id`, `kind`, which is `check`, `heldForSeconds`, `organization`, `repository`, `command`, a list of texts with a first one that is not empty, `parts`, a list of objects with `path` and `commit`, `bundle`, a text in Base64 or `null`, and `endsAfterSeconds`, a whole number from 1 to 3600. The computer passes over what else it holds.

It ends with 0 when there was no check, and when the server took the end of one or its return, whatever that end was. Else it ends with 1. Its standard error says in each case what happened, and holds neither the key nor a word of the command of the check.

#### Scenario: A check is run

- **WHEN** `checks` names `plat` of O after `engine`, the server has C with further fields in the answer, in `work` and in the part, with the command `["sh", "-c", "cat file; echo beside >&2; exit 3"]`, A holds `file` with `one`, and `hivemind check take` runs
- **THEN** the server gets `POST /holds` with `{"kinds":["check"],"checks":[{"organization":O,"repository":"engine"},{"organization":O,"repository":"plat"}]}`, then `running` of C and then its end with the exit status 3 and the output `one` and `beside`, each in a line, the command ends with 0, and its standard error holds the identifier of C and the status 3 and neither the key nor `beside`

#### Scenario: No check

- **WHEN** `work` is `null`
- **THEN** the command ends with 0, its standard error says that there is no check, and the server gets no other request

### Requirement: An answer of another form gives no check

An answer to `POST /holds` gives no check when it has another status than 200, is larger than 4,300,000 bytes, or has another form, when the settings do not name the repository of that organization, and when the paths of the parts do not begin with `.`, name one path twice, or hold one that is absolute or has a name that is empty, `.` or `..`. A commit is 40 or 64 digits of the base 16 in lower case. The command then runs nothing, tells the server nothing, and ends with 1 and a line that says why.

#### Scenario: An answer that gives no check

- **WHEN** the server answers with 500, with a body that is no JSON, without `parts`, without `bundle`, with another `kind`, with `id` as `x`, with the repository `plat`, with another organization, with an empty command, with `endsAfterSeconds` as 0, 3601, 86400 and `"60"`, with the paths `["a"]`, `[".", "."]`, `[".", "/a"]`, `[".", "a/../../b"]`, `[".", "a/./b"]` and `[".", "a//b"]`, with the commits `HEAD`, 41 digits and 40 in upper case, with a bundle that is no Base64, and with more than 4,300,000 bytes, each in a run of its own
- **THEN** each run ends with 1 and a line on its standard error, the server gets no second request, and no folder of a check is there

#### Scenario: A commit of 64 digits

- **WHEN** the checkout is a repository whose commits have 64 digits, and C has its commit
- **THEN** the check runs on it

### Requirement: A computer runs checks only after its person named their repository

While the settings hold no `checks`, or an empty list, the command sends no request and ends with 1 and a line that names `checks` and the settings file. The key `take` changes nothing for a check, and `checks` changes nothing for a work.

#### Scenario: The key is missing

- **WHEN** the settings hold no `checks`, and in another run `[]`, with `take` as `true` in both
- **THEN** each run ends with 1, its standard error names `checks` and `~/.hivemind/settings.json`, and the server gets no request

#### Scenario: The taking of works is off

- **WHEN** `take` is `false`, the server has C, and `hivemind check take` and `hivemind work take` run
- **THEN** the first runs C, and the second ends with 1 and sends no request

### Requirement: The open sessions have the computer take checks

While a session is open and the settings name a repository in `checks`, its companion starts `hivemind check take` once 30 seconds are over since the last run of it on the computer ended, whichever session had it started, in a process that outlives the companion. The pause grows after runs that failed at the server and after a return with `no-closed-place` or `not-prepared`, and the server can lengthen it with `Retry-After`, as the spec `asking-while-a-session-is-open` says of a round. It starts none while the computer is busy, and none while a check is at work. The pause of the checks and that of the works do not change each other.

#### Scenario: A session is open

- **WHEN** a session gets a companion, `take` is `false`, and the server has C, and in another case the settings hold no `checks`
- **THEN** the server gets the end of C, and no `POST /holds` with the kind `session`, and in the other case no request

#### Scenario: Two sessions are open

- **WHEN** two sessions have a companion each, and the server has no check
- **THEN** each `POST /holds` with the kind `check` comes 30 seconds or more after the one before

#### Scenario: The session ends while the check runs

- **WHEN** C runs for 5 seconds, and the session whose companion took it ends in the first of them
- **THEN** the companion ends, and the server gets the end of C

#### Scenario: A busy computer

- **WHEN** the load is as high as `load` says, and a session is open
- **THEN** the server gets no `POST /holds` with the kind `check`, and gets one once the load is lower

#### Scenario: A check is at work

- **WHEN** a check runs that a person started, the pause is over, and a companion looks
- **THEN** the server gets no further `POST /holds` with the kind `check`

#### Scenario: The pause

- **WHEN** a run found no check, and in other cases the server answered it with 500 twice in a row, gave `Retry-After` with 90, or the run returned C with `not-prepared`
- **THEN** the pause that is kept for the next run is 30 seconds in the first case, 60 and then 120 in the second, 90 in the third and 60 in the fourth, and that of the works is as it was

### Requirement: One check at a time

While one check is at work on the computer, a second run of the same person sends no request and ends with 1 and a line that says so. When the process of a run is gone before its check is over, the command of the check ends with it, but for a process that left its group. The later run first ends each process that the stopped one left and deletes its folder.

#### Scenario: Two runs at once

- **WHEN** C runs, and `hivemind check take` runs once more
- **THEN** the second ends with 1 before the first and says that another run is at work, and the server gets one `POST /holds`

#### Scenario: A run that was killed

- **WHEN** a run is killed with the signal 9 while the command of C sleeps for an hour
- **THEN** the process that slept is gone within 10 seconds, without a further run

#### Scenario: A run after one that was killed

- **WHEN** a run is killed with the signal 9 while a process that the command of C started in a session of the operating system of its own sleeps for an hour, and another run starts
- **THEN** the second runs its check, and the process that slept and the folder of the first check are gone

### Requirement: The code is made from the checkout and the bundle

The computer makes a new folder for the check, and puts each part at its path in it, as a repository with the one commit of the part and its files. It takes the commits from the checkout, from the repository at the path of the part in the checkout, and from the bundle. A path that a link leads out of the checkout gives none. When a commit is missing, it runs `git fetch` in the checkout and in those repositories, and looks once more. A commit that is still missing has the check returned with the reason `code-not-here`. The code is made within 10 minutes after the check was given, or the check is returned with `not-prepared`. The checkout keeps its files, its branch, its index and its settings. A file that the checkout holds and no commit of the check does is not in the folder.

#### Scenario: Another commit than the checkout has out

- **WHEN** the checkout has a later commit out, with a changed file, an untracked one and a file in the index, and C has the command `git status --short; git log --format=%H; ls`
- **THEN** the output is A and the names of the files of A alone, and the checkout is as it was

#### Scenario: What the sender added

- **WHEN** the bundle holds a commit on top of A that the checkout does not have, C has it as its part, and in a second run the bundle is needed and does not come
- **THEN** the first check sees the file of that commit, the second is returned with `code-not-here`, and the checkout has that commit in neither case

#### Scenario: A part within the checkout

- **WHEN** A holds a submodule at `tools/words`, which the checkout has out, and C has a second part `tools/words` with a commit of it that the submodule does not have out, and in another run one that the remote of the submodule got after its last fetch
- **THEN** in each run the file of that commit is at `tools/words` in the folder of the check, and `git log --format=%H` there gives that commit alone

#### Scenario: A commit that was pushed since

- **WHEN** the part of C is a commit that the remote of the checkout got after its last fetch
- **THEN** the check runs on it

#### Scenario: A link to another repository

- **WHEN** the checkout has at `tools/words` a link, which A does not hold, to another repository of the person, and C has a second part `tools/words` with a commit of that repository
- **THEN** the check is returned with `code-not-here`

#### Scenario: A remote that does not answer

- **WHEN** a commit of C is missing, and `git fetch` waits without an end
- **THEN** 10 minutes after the check was given it is returned with `not-prepared`, and that `git` is gone

### Requirement: A check runs in a closed place

The command, and each program that writes a file of its code, runs in the closed place. There it can write to the folder of the check alone, and read that folder, what `reads` of the settings names, and the folders of the operating system and of its installed programs. On macOS it reads of these only what each user of the computer may read. It has no network, and reaches no program that runs outside the closed place, no keychain, no clipboard and no screen, and cannot have the system start a program for it. It does not see the arguments or the variables of another process. On Linux it has a `127.0.0.1` of its own, and on macOS none.

It has the variables `HOME`, `TMPDIR`, `XDG_RUNTIME_DIR`, `PATH` and `LANG` and no other, but for `PWD` on Linux, which names the folder in which it starts. `HOME`, `TMPDIR` and `XDG_RUNTIME_DIR` name folders of the check, which hold nothing of the person, `PATH` is that of `hivemind`, and `LANG` is `C.UTF-8`. A path of `reads` that lies in the home of the person stands at the same path in `HOME` as well.

#### Scenario: What the person has

- **WHEN** the command reads `~/secret` by its full path, a file that the person alone may read in a shared temporary folder and, on macOS, another such file beside the installed programs, and lists the home of the person and the folder that holds the homes of all persons
- **THEN** the output holds neither the content of one of the files nor the name of a file of a home, but for `.hivemind`, in which the folder of the check lies

#### Scenario: The variables

- **WHEN** `hivemind` was started with the variable `TOKEN` and a `PATH` of the test, and the command prints its variables and lists `HOME` and `XDG_RUNTIME_DIR`
- **THEN** `HOME`, `TMPDIR` and `XDG_RUNTIME_DIR` name three folders within the folder of the check, the two that were listed are empty, `PATH` is that of the test, `LANG` is `C.UTF-8`, and `TOKEN` is not there

#### Scenario: What it writes

- **WHEN** the command writes into the home of the person, into the checkout, into the shared temporary folder of the computer, into another folder in which the person may write, and into its own folder
- **THEN** the file in its own folder alone is there while the command runs, and none of the others after it

#### Scenario: The network

- **WHEN** the command connects to a server of the test at `127.0.0.1`, to one at a socket file in the home of the person, and to an address outside the computer, and looks up the address of a name
- **THEN** it reaches nothing, and no server of the test gets a connection

#### Scenario: A server of its own

- **WHEN** the command starts a server at `127.0.0.1` and connects to it
- **THEN** on Linux it gets the answer of that server, and on macOS it gets none

#### Scenario: The other processes

- **WHEN** a process of the person has the argument `2b9e7d10` and the variable `MARK` with `7c5dcf5d`, and the command reads both with the calls of the system and ends that process with a signal
- **THEN** the output holds neither of the two, and the process goes on

#### Scenario: What the system does for a program on macOS

- **WHEN** on macOS the command hands `/usr/bin/touch` with a path in the home to `launchctl submit`, reads the clipboard and the list of the keychains, and takes a picture of the screen
- **THEN** no file is at that path, the output holds neither what the clipboard held nor the name of a keychain, and no picture is there

#### Scenario: A folder that the person opened

- **WHEN** `reads` names `~/.store`, which holds `package` with `one`, and the command reads it at `$HOME/.store/package` and at its full path, and writes a file into it
- **THEN** the output holds `one` twice, and `~/.store` is as it was

#### Scenario: A link in the code

- **WHEN** A holds the link `tools`, which leads to a folder in the home of the person, and C has a second part `tools/words`
- **THEN** nothing is written into that folder, and the check is returned with `code-not-placed`

#### Scenario: No closed place

- **WHEN** on Linux the program that makes the closed place is missing, and in another case it ends with an error before it starts anything
- **THEN** no command of the check runs, and the server is told that C is returned with `no-closed-place`

### Requirement: The server hears of the check with `PATCH /checks/<identifier>`

The computer tells `{"state":"running"}` before it makes the code, and again every 20 seconds until the check is over. Then it tells one of these:

| What happened | What is told |
| --- | --- |
| The command ended | `{"state":"ended","exitStatus":<its status>,"output":<text>}` |
| A signal ended the command | The same with 128 and the number of the signal together as `exitStatus` |
| `endsAfterSeconds` were over since the command began, or its output grew above 100,000,000 bytes | The same with `null` as `exitStatus` |
| The command was not started | `{"state":"returned","reason":<word>}` |

The word is `no-closed-place`, `code-not-here`, `code-not-placed`, or `not-prepared` when a folder or a program of the computer failed. The output is what the command wrote to its standard output and its standard error, in the order in which it wrote, and its last 1,000,000 bytes when it is longer. Bytes that are no UTF-8 stand as `U+FFFD`, and a control character other than a tab and a line feed is left out.

#### Scenario: A long check

- **WHEN** the command runs for 45 seconds
- **THEN** the server gets `running` three times and then the end

#### Scenario: The time is over

- **WHEN** `endsAfterSeconds` is 2, and the command starts a second process and both sleep for an hour
- **THEN** the server gets the end with `null` within 10 seconds, and neither process is there

#### Scenario: A command that a signal ends

- **WHEN** the command ends itself with the signal 9
- **THEN** the server gets the end with 137

#### Scenario: A long output

- **WHEN** the command writes `first`, 1,000,000 letters and `last`, in another run the byte 255, an escape sequence of a color, a tab, a line feed and a carriage return, and in a third more than 100,000,000 bytes without an end
- **THEN** the output of the first ends with `last`, does not hold `first` and has 1,000,000 bytes, that of the second is `U+FFFD`, the sequence without its first character, the tab and the line feed, and the third ends with `null`

#### Scenario: A computer that cannot prepare a check

- **WHEN** a path of `reads` is not there
- **THEN** the server gets `running` and then the return with `not-prepared`, and the command ends with 0

### Requirement: A word that the server answers can end the check

When the answer to `running` has a state other than `running`, or the status 404 or 409, the computer ends the check and tells nothing more of it. Any other answer, and none, changes nothing: the check goes on. An end or a return that the server did not take is told again every 20 seconds for 10 minutes, and then given up, and the command ends with 1.

#### Scenario: The sender ended the check

- **WHEN** the command sleeps for an hour, and the server answers the second `running` with `canceled`, and in other runs with 404 and 409
- **THEN** the process is gone within 10 seconds after that answer, the server gets no further request on C, and the command `hivemind check take` ends with 1

#### Scenario: The server is away

- **WHEN** the server closes the connection of the first `running` without an answer, answers the second with 200 and no state and the first telling of the end with 503, and then takes the end
- **THEN** the server gets the end twice, 20 seconds apart and with the same output

#### Scenario: The server stays away

- **WHEN** the server answers each telling of a return with 503
- **THEN** it gets the return 31 times, with 20 seconds between two of them, and then no more

### Requirement: Nothing of a check stays on the computer

When a check is over, in whatever way, each process that it started is gone, also one that left its group, and its folder is deleted, also where the check took the right to write from a folder of its own. On macOS a process that left its group is known by the `HOME` with which it was started or by the folder in which it works. One with another `HOME`, or one of the operating system, that works in a folder outside that of the check can stay, in the closed place in which it began.

#### Scenario: A process that stays behind

- **WHEN** the command starts a process that leads a session of the operating system of its own and sleeps for an hour, takes the right to write from a folder that holds a file, and ends with 0, in another run stays until its time is over, and in a third until the server answers `canceled`
- **THEN** in each run the process is gone, and `~/.hivemind/checks` holds no folder of the check, and the server gets the end with 0 in the first, with `null` in the second, and none in the third
