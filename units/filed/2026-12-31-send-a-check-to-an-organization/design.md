# Design

## Context

The server takes a check with `PUT`, tells of it with `GET` and ends it with `PATCH`. It refuses a check with `no-computer` when no other computer asked for checks of that repository within the last 90 seconds. A check that no computer began within 10 minutes is lost. The computer that runs a check looks for its commits in its checkout, then in the bundle, and then at the remote.

## Decisions

### The code is a commit that is made beside the checkout

`hivemind` makes a repository of its own in a temporary folder. It reads the objects of each repository of the checkout through `alternates`, and writes the new ones into its own folder. The index is a copy of that of the checkout, so that git reads only the files that changed.

Reason: the tests that a person or a session wants to run are those of the files that stand there now. A commit for each try would stand in the history of the branch.

Rejected:

- To send the commit that is out, and to refuse a checkout with changes. A session runs its tests before it commits.
- `git stash create`. It leaves new files out, and writes its objects into the repository of the person.
- An archive of the files. It has each file for each check, which is more than the server takes, and the other computer would run without a repository.

Cost: a new file that no ignore file names is sent. The proposal and the README say so.

### The remote is asked which branches it has

`git ls-remote` runs for each repository before a check. A commit that a branch of the remote holds is left out. Where the repository does not have the commit that the remote names, the branch went on there, and the commit that the repository knows of it takes its place. When the branch was set back to a commit that the repository does not have, the other computer returns the check, and the command ends with 75.

Reason: a branch that was merged is often deleted at the remote while the checkouts go on naming it. A bundle that relies on such a branch gives a check that no other computer can make.

The remote counts only for a repository that the other computer can know: the checkout, and each repository that the commit of the one around it names, as it names a submodule. The other computer has nothing of a clone that only the sender placed in the checkout, and does not know its remote, so the bundle holds all of its commits.

Rejected: to rely on what the checkout knows of the remote. It costs no request, and it is wrong after each deleted branch.

Cost: about a second for each repository that has a remote.

### 75 says that this check is still to be run

Each case in which no exit status of the check came back ends with 75, the status that `sysexits.h` names for a failure that can pass. 124 is what `timeout` gives for a command whose time was over.

Reason: whoever calls has one question, which is whether to run the command here. A script asks it in one line: `hivemind check run … ; [ $? -eq 75 ] && make test`.

Rejected:

- 1 for a failure of `hivemind`. Tests that failed end with 1 too.
- To run the command on this computer by itself. The person of a busy computer wants to decide that, and a command of 75 lines of output would then come from two places.

Cost: a command that ends with 75 itself cannot be told from it by the status. The standard error tells.

### A check waits for 2 minutes

The server believes that a computer is there for 90 seconds after its last ask, and a computer asks every 30 seconds. After 2 minutes each computer that was there is at work with another check or has gone.

Rejected: to wait for the 10 minutes after which the server calls a check lost. The command would have been over on this computer in most of these cases.

### The end is asked for every 5 seconds

The server answers a `GET` of a check that is not over without a database of the organization. 5 seconds are little beside a command that is worth sending.

Rejected: one request that stays open. The server would hold it for up to an hour, and a computer that sleeps loses it.

### A signal is waited for by a thread

The signals are blocked before the first other thread begins, and one thread waits for them. It ends the wait of the command with a message, and the command cancels the check and removes its folder on its usual way out.

Reason: a handler of a signal can do almost nothing, and the crate `nix` offers waiting without code that the compiler cannot check. A program that `hivemind` starts inherits the blocked signals. It runs in a group of its own, which `hivemind` ends with `SIGKILL`.

Cost: `hivemind` that is killed with `SIGKILL` leaves the check running until its time is over, and its temporary folder.

### The output is shown without control characters

The computer that runs a check takes them out already. The sender does it once more, because it cannot know which program told the end.

## What cannot be undone

A command and its output stand in the database of the organization after a check. `hivemind` has no command that takes them out.

## Models

None. The requests of one check are a line, and each way out of it is a row of the table in the spec, which a test runs.

## Scenario review

8 requirements were searched. The run returned 66 clauses, 28 of them not shown or shown in part, and 9 behaviors.

Ended: 2026-12-31T06:48:44Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The 5 seconds between two requests | | The server is away for a moment; A check that passed |
| An answer with 200 to a second `PUT` counts as no taking | The server took the check when it answers with a status from 200 to 299 | The server is away for a moment |
| A file whose index and folder differ | | What was not committed |
| `hivemind` as the author | | Who made the commit |
| A repository that is no submodule | | Repositories within the checkout |
| The repositories within the checkout stay as they are | | The checkout after a check |
| A clone in a folder that git ignores is sent | Each repository within the checkout that has a commit out and that git does not ignore | Repositories within the checkout |
| A new repository without a commit is left out, and nothing says so | Git cannot make the commit, as with a new folder that is a repository without a commit | Nothing is sent |
| The commits that lead to a part | | Commits that were not pushed |
| The commit that the checkout knows of a branch | | A branch that went on at the remote |
| A repository without a remote | | Several repositories |
| A branch that was set back at the remote counts with the commit that it had | A branch counts with the commit that the remote has there when the repository has that commit | A branch that went back at the remote |
| The words on the waiting and on the end | | A check that passed; A check that failed |
| The command asks on without an end at answers of another form | A `GET` whose answer tells no state is passed over, and after 10 minutes the command cancels | Answers that tell no state; The server stays away |
| The command does not cancel after three answers with 503 | A request fails also with a status of 500 or above | The server does not take the check; The server stays away |
| A remote that stays silent | | A remote that stays silent |
| What the line of a refusal says, and what it does not hold | | The server refuses |
| A check that waits, and one whose `PUT` has no answer, at a signal | | A signal while the check is not over |
| The 15 seconds | | A signal while the server is silent |
| A canceling that failed is not told | When that request fails, a further line says that the check can go on | A signal while the server is silent; The server stays away |
| A line feed in the name of a computer, and a word of the server | A name of a computer and a word of the server stand in one line | What another computer wrote is shown as text, both scenarios |
| What the standard error names at a wrong form | | Words that do not fit |
| An empty organization is sent | A text that is not empty | Words that do not fit |

Asked:

- none

Dropped:

- `.` first, the numbers of `--ends-after`, 3 times in all, `null` as the bundle, and the line feed of an output: a scenario of another requirement shows each of them
- The output holds both what the command wrote to its standard output and to its standard error, and the last 1,000,000 bytes alone: the spec `checks-of-an-organization` says so, and the proposal names it among the costs

Not searched: the sentences and the scenarios of the table.
