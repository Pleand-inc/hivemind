# Design

## Context

- `release/install.sh` cleans up when it ends. It deletes the folder of the new version when that folder came with this try and the link at the place does not name it.
- `/bin/sh` of macOS is bash 3.2. When an `echo` there cannot write, the text stays in the buffer of the shell, and the next command substitution gets it before its own output. The cleaning up reads the link with `$(readlink "$place")`, got the line `hivemind … is installed …` before the path, took the version for one that is not in use, and deleted it. Seen on macOS with `0.5.0`. With dash and bash on Ubuntu 24.04 the version stayed.
- It is so whether the signal of a broken pipe is ignored or not, because bash cleans up after that signal too. Dash does not: there the signal ends the script without the cleaning up, and the files of the try stay until the next installation.

The level is the architecture level, for what an installation leaves on the computer.

## Decisions

### Once the link is renamed, the cleaning up has no version to delete

`put_in_use` empties `brought` right after the rename.

Reason: from the rename on, the script knows that the version is in use and does not have to read it from the link.

The comparison with the link stays. A signal can end the script after the rename and before `brought` is empty, and nothing was printed at that moment, so the link is read right.

Rejected:

- To write each line with `|| true`. Each later line would have to keep to it, and the text would still stay in the buffer.
- To read the link in another way than with a command substitution. The cleaning up would still rest on what the shell hands it after a failed output.

### `PIPE` ends the script as the other signals do

The script ends with 141 and cleans up.

Reason: a reader that leaves is the common way to cut the output off, and the files of the try would stay after it.

### The script does not end with 0 when it cannot write its output

Reason: the one who started it did not get all that it says, such as the line on `PATH`.

Cost: `hivemind update` ends with 1 then, although the new version is in use.

## Scenario review

One run searched 1 requirement with 2 scenarios. It returned 4 clauses, 2 of them shown in part, and 2 behaviors that every scenario passed.

Ended: 2026-12-31T14:26:15Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The version stays when the script ends after its first line | | "A reader that leaves after the first line" |
| The version stays after each signal, not after `TERM` alone | The requirement names the four signals that the script catches. `KILL` cannot be caught, and the requirements on an installation that was killed hold for it | "A signal right after the new version came into use" |
| The script ends with 0 when it cannot write its output | "it ends with a status other than 0" | "An output that cannot be written" |

Asked: none.

Dropped:

- An older version than the two stays after such an end. The main spec says so of an installation that was killed, and the requirement now allows it with the sentence on another version.

Not searched: the scenarios and the sentences of the table.
