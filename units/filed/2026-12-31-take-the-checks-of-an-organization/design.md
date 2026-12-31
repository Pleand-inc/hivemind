# Design

## Context

A server keeps a line of checks that members of an organization sent. A computer asks it with `POST /holds`, the request with which it asks for a work. The answer holds the command, the commits and, when the remote of the repository lacks one, a bundle. A check that nobody told `running` of is given to another computer after 60 seconds, and one whose computer is silent for 90 seconds is lost.

What holds from before and is not opened here: the computer asks outward only; no program of `hivemind` stays up when no session lives and nothing runs; what decides is on the server.

## What the systems do

Tried on 2026-12-31 on macOS 27.2 on Apple silicon.

| What was done | What came of it |
| --- | --- |
| One commit was put into a new folder with `git init` and `git fetch --depth 1` from a checkout | 0.25 seconds for this repository, 2.1 for one whose files take 30 MB when they are compressed |
| `sandbox-exec` with a profile that allows everything but the files of the person, the writing outside one folder and the network | The clipboard, the settings of the person and the list of the jobs of the system could be read as long as the lookup of services was allowed. With two services allowed, none of them could |
| The same place, and `sysctl` with `kern.procargs2` for a process outside | It gave the arguments and the variables of that process. With the names `kern.procargs` denied it gave nothing |
| The same place, and `launchctl submit`, `open`, `osascript`, `screencapture`, `crontab`, `at`, `security` | None of them did its work |
| `cargo build --offline` in the closed place, with the folder of the registry open for reading | Ended with 0 after 21 seconds |
| `pnpm install --offline` in the closed place, with the store open for reading | It wanted to write its locks into the shared temporary folder. With `XDG_RUNTIME_DIR` in the folder of the check it wrote them there, and ended with 0 after 3 seconds |
| The process that had started `sandbox-exec` was ended | The programs in the closed place went on |
| A test that starts a server at `127.0.0.1` in the closed place | It failed |

`bwrap` was tried on the same day on Ubuntu 24.04 under Windows: the home folder, the network and the socket of a container engine were out of reach, and tests that need none of them passed.

## Decisions

### A command of its own runs a check

`hivemind check take` asks, runs and tells. The companion starts it as a process of its own and does nothing else about checks.

Reason: a check can run for an hour, and the session whose companion found it can end before. A person can start the same command to see that the computer is set up. The rounds of works stay as they are.

Rejected:

- One request for both kinds in the round of the works. It would save a request every 30 seconds, and it would tie the pause, the limit of the sessions and each failure of one kind to the other.
- A program that stays up. Nothing would tell the person that it runs, and it would outlive a logout.

Cost: each round starts a process and sends a request of its own.

### The person names each repository

An entry of `checks` holds the organization, the repository and the folder of the checkout. The server gives a check of another repository to nobody who did not ask for it, and the computer looks once more at what it got.

Reason: one line of the settings says whose commands run here, and on what. The checkout gives the code that both sides have, so that the sender sends the difference alone.

Rejected: one switch for the whole computer. A repository that the computer does not have would be fetched with the rights of the person because another person asked for it.

### The place is closed by what the system has

On macOS `sandbox-exec` starts the command under a profile, and on Linux `bwrap` in namespaces of its own. The profile denies the lookup of services but for two that tell the name of the user, because a service that runs outside does things for whoever asks.

Rejected:

- A container. It needs an engine that runs on each computer, and on macOS a machine of Linux, in which a check of a program for macOS cannot run.
- A user of the system of its own. Making one needs the rights of an administrator, and the network stays open.
- The network, or `127.0.0.1` alone, on macOS. A browser, a database and an agent of the person listen there, and each of them can hold a sign-in.

Cost: `sandbox-exec` is marked as deprecated by Apple, and it still works in macOS 27. When it is gone, the computer returns each check with `no-closed-place`.

### The files of the check are written from within the closed place

`git` puts the commits into a repository in the folder of the check before anything of the check is in it. Every program that writes a file of the code after that runs in the closed place, `git checkout` among them.

Reason: a commit can hold a link that leads out of the folder, at a path into which a later part is written. In the closed place the system refuses the writing, whatever the commit holds.

Rejected: a look at each path before it is written. It would have to know each way in which a file system follows a link.

### The commits come through a repository between

A new repository outside the closed place borrows the objects of the checkout and of the repositories in it, takes the bundle in, and gives the commits on. The checkout is read alone, but for `git fetch` when a commit is missing.

Reason: a bundle needs the commits on which it stands, and those of several repositories can stand in one bundle. Taken into the checkout, what another person sent would stay in it.

### What a check left is found in two ways

The command of a check leads a group of processes, and the group is ended with it. A process of `/bin/sh` in that group waits for a line from `hivemind` and ends the group when `hivemind` is gone without one. A process that left the group is looked for afterwards: on Linux it ends with its namespace, and on macOS `hivemind` ends each process that was started with the `HOME` of the check or that works in its folder.

Reason: macOS keeps the variables of a program of the operating system from every other process, so `HOME` alone finds no `sleep` and no `perl`. The folder finds these.

Rejected: a command that ends every process of the same closed place from within one. It would end each process of the person if the place were not closed.

Cost: a shell that the person opened in the folder of a check is ended with it.

### The end is told until it is taken, for 10 minutes

The server keeps the end of a check in a database that can be asleep or away. Ten minutes are longer than each such pause that the pauses of a round allow for, and a check whose end nobody takes for longer is one that the sender gave up.

### No model and no proof

The order of the requests of one check is a line without a branch but for the end by the server, and the server settles each race between two computers. The tests run each of these ways.

## Scenario review

11 requirements were searched. The run returned 85 clauses, 48 that no scenario showed or that the scenarios showed in part, and 7 behaviors. It read the specs and ran nothing.

Ended: 2026-12-31T06:23:46Z

Cut:

- "An answer of another form gives no check" was split from "`hivemind check take` asks for one check with `POST /holds`", because it states what an answer is refused for, and the other what is asked and how the command ends.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A check may last longer than an hour | "`endsAfterSeconds`, a whole number from 1 to 3600", as the proposal says | "An answer that gives no check" with 3601 |
| Each open session has a pause of its own for checks | "since the last run of it on the computer ended, whichever session had it started" | "Two sessions are open" |
| The command of a run that was killed goes on | "When the process of a run is gone before its check is over, the command of the check ends with it" | "A run that was killed", "A run after one that was killed" |
| The making of the code lasts without an end | "The code is made within 10 minutes after the check was given" | "A remote that does not answer" |
| A part is taken from a repository to which a link in the checkout leads | "A path that a link leads out of the checkout gives none" | "A link to another repository" |
| The check reads a private file that lies outside the homes | "On macOS it reads of these only what each user of the computer may read" | "What the person has" with a file beside the installed programs |
| Two entries name one repository of one organization | "no two objects name one repository of one organization" | "Checks of another form" |
| The entries are sent in their order, further fields are passed over, and the standard error holds no word of the command | | "A check is run" |
| Each form in which an answer is refused | | "An answer that gives no check" |
| A commit of 64 digits | | "A commit of 64 digits" |
| `checks` changes nothing for a work, and `take` nothing for a check | | "The taking of works is off", "The key is missing" |
| The pause grows, follows `Retry-After` and is not that of the works | "and after a return with `no-closed-place` or `not-prepared`" | "The pause" |
| No run is started while one that a person started is at work | | "A check is at work" |
| The checkout keeps its index and its settings | | "Another commit than the checkout has out" |
| `git fetch` runs in the repository at the path of a part | | "A part within the checkout" with a commit that was pushed since |
| No screen, no other process and no signal to one, and the server of its own | | "The other processes", "What the system does for a program on macOS", "A server of its own" |
| `PATH`, `LANG`, `TMPDIR` and `XDG_RUNTIME_DIR` | | "The variables" |
| `code-not-placed` | | "A link in the code" |
| A signal gives a status | "The same with 128 and the number of the signal together as `exitStatus`" | "A command that a signal ends" |
| An output above 100,000,000 bytes, a tab and a line feed | | "A long output" |
| `running` is told before the code is made, and `not-prepared` | | "A computer that cannot prepare a check" |
| The status 409, and no answer at all | | "The sender ended the check", "The server is away" |
| A return is told again, and the telling is given up | | "The server stays away" |
| The cleaning after each way of an end | | "A process that stays behind" |
| 100 entries, the longest name, an empty one and a UUID in upper case | | "The most checks", "Checks of another form" |

Asked:

- none

Dropped:

- none

Not searched: the scenarios and the sentences that this review added.
