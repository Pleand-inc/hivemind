# Design

## Context

- The watcher of a session is a process that lives as long as the session. It looks every 10 seconds whether the process of the session is there.
- `claude stop <id>` ends a session in the background. On 2026-12-31 it ended with 0 within a second, the process was gone from `claude agents --json` 3 seconds later, and a second call for the same id ended with 0 too. For an id that it does not know it ends with 1.
- The computer passes over a field of an answer that its spec does not name.

## Decisions

### The server says the time, with the work

The time belongs to the kind of the work: one that a program made needs a limit, and one that a person handed over and watches needs none. A key of the settings was rejected, because it would hold for each work alike.

A word of the server in its answer to a heartbeat was rejected. The answer to a heartbeat changes nothing on the computer, and a server that is away would leave the session without its limit.

### The watcher ends the session

It is the one program that is there for as long as the session is. When it was gone and a run started it again, it finds the time in the record of the work.

### The record holds the moment of the end

The run writes it when it found the session. The moment is one of the clock of the day, because the clock that is never set back begins anew with each start of the computer and cannot be kept in a file. A clock that is set back lets the session live longer by as much.

The time stays the one that came with the work first. A server that gives the work once more with another time changes nothing, as it changes nothing of the text of the work. A server that wants to lengthen a time was rejected, because no server asks for it.

### The program that ends a session is a setting

`agent` and `sessions` are settings, because the agent can be another one than Claude Code. The program that ends a session belongs to the same agent. A signal to the process of the session was rejected: a session of Claude Code in the background is a process that its service can start again.

### Only the process says that the session ended

What the program prints and how it ends counts for nothing. While the process of the session is there, the watcher starts the program again a minute later, by the clock that is never set back, because that minute lies within the life of one watcher.

A process that took the place of the one before is ended too. A rule that spares a session which a person opened again was rejected: the watcher ends about half a minute after the session, so it meets such a process only within that time, and the same rule would spare a session that the agent began again by itself.

### A session without a watcher goes on

A run starts a watcher again for a session whose work has no end yet, and only where the computer takes work. A watcher for the other sessions would change which processes run on every computer, for the rare case that a watcher was killed.

### The settings that were read last hold

A watcher that finds no settings at the moment of the end uses the program that they named last, as it does for the list of the sessions. A session would otherwise outlive its time because a person was writing the file.

### The end of the work changes nothing

A session that told its end and lives on is ended at the same moment. A second rule for it was rejected: the server gave the time to the session, and nobody waits for a session that did its work.

## Scenario review

5 requirements were searched. The run returned 58 clauses, 25 that no scenario of their own requirement showed or that the scenarios showed in part, and 5 behaviors. It read the specs and ran nothing.

Ended: 2026-12-31T02:35:21Z

Cut:

- "The watcher ends a session whose time is over" held two behaviors: when the watcher starts the program, and what it does while the session goes on after that. It was split. The second is "The watcher tries again while the session goes on".
- "The program does not end the session" went to the second requirement. Its case of a program that does not end by itself became the scenario "The program does not end".

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The time of the day alone counts, also when it was set back | "by the time of the day alone" | "The time of the day was set back" |
| Without a shell | | "The time is over", with the word `a $HOME b` |
| What the program prints counts for nothing | | "The program does not end the session", whose program says that it stopped the session |
| The watcher waits for 10 seconds at most | | "The program takes its time" with 5 seconds, and "The program does not end" with 8 and 13 |
| The watcher ends no session but the one whose time is over | | "The time is over", beside the session of a second work |
| The time changes with a work that is given once more | "the time of its session stays the one that came with it first" | "A work that is given once more with another time" |
| Nothing starts the program while the settings cannot be used | "those that they named last" | "The time is over while the settings cannot be used" |
| The minute to the next try goes by a clock that was set back | "by the clock that is never set back" | that sentence |

Two requirements of the main spec did not fit the new program, and the delta changes them: "The watcher goes by the settings and the key of the time" and "The watcher hands the key to no other program".

Asked:

- none. The behaviors that nothing written settled are settled by the decisions above, each of which a later change can turn around.

Dropped:

- "does everything else as before": the clause was taken out of the requirement, because it asks for nothing of its own.
- A session without a watcher, and a process that took the place of the one before: the requirement now allows both.
- 7 clauses of the answer to `POST /holds` and 12 of the settings: scenarios of the main specs under other requirements show them, or the delta does not change them.

Not searched: the scenarios and the sentences that this review added.
