# Design

## Context

- `specs/requests-to-the-server/spec.md` calls the act `open`, sends it as `PUT /works/<name>` with the state `open`, and names it in the tables of the answers and of the refusals.
- The code takes the word of the command and the word of the act from one place, `Act::word`. The usage line and the message after an answer that is not clear print it. The message on the parts that are left after `complete` holds the word by itself.
- Sessions that are open and written guides give `hivemind work open`.

The level is the architecture level, for the compatibility of the two names and for the border between the command and the contract with the server.

## Decisions

### The command is `add`, and `open` is taken as a second name for it

Reason: `add` is the common word for making a thing. `open` goes on to work, because a session that read it in a guide would else get an error for a command that worked before.

Rejected:

- `add` alone. It breaks the open sessions and the written guides on the day of the update.
- Both names in the help. A reader then has to find out whether the two differ.
- A line after `open` that tells the session to use `add`. The output of `open` would no longer be that of `add`, and the standard error of a command that did what it asks is empty.

### A usage or a message after `open` names `add`

Reason: this is where a session that gives the earlier word learns the present one. The words behind the two are the same, so the line is right for what it typed.

The command line is read with `clap`. By a reading of its source, without a run, a hidden alias of a command does this: the help leaves it out, and the look-up of a command by its word finds it.

### The contract with the server keeps `open`

Reason: the state of a work that nobody holds is `open` there, and the act is named as the state. A server gains nothing from another word.

One sentence ties the two, in the requirement of `holding-work` that lists the commands. In that spec "the server got `open`" goes on to name the act, and every other place names the command `add`. `requests-to-the-server` is not changed: a person who writes a server reads that spec alone and has no need of the word that a session types.

Cost: the command and its act have two names. In the code the word that is typed and printed is then another one than the word of the act.

## Scenario review

One run searched 2 requirements with 14 scenarios: 21 clauses, 7 not shown or shown in part, 0 behaviors. In the other seven modified requirements only the name of the command changed, and they were not searched.

Ended: 2026-12-31T08:41:53Z

Cut:

- Written: the requirement "`hivemind work open` is taken as `hivemind work add`" with three scenarios, one for words that are read, one for words that are not, one for the help. The first one also covers the message after an answer that is not clear, because no scenario of the main spec shows its name of the command.
- Reworded: eight requirements of the main specs and the Purpose of `holding-work`, for the name of the command, and one sentence that ties it to the act `open`.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `open` prints the same also when its words cannot be read | none | "Words behind `open` that cannot be read" compares the standard error with that of `add` |
| `add` takes more than one `--part` and sends them in their order | none | "The same words behind each of the two" gives two parts |

Asked:

- none

Dropped:

- The messages of other commands name `add` alone: the scenarios of the requirement on what `complete` prints show it.
- `start` with a request and no part, and with one part: "A record that holds what was given" and "A work that this session held before" show it.
- `list` prints the works: the requirement on what `hivemind work list` prints shows it.
- The two options on the organization at each command: "Two options say of which organization a work is" shows it.

Not searched: the two scenarios that the first table names, as they are now
