# Design

## Context

- A round begins 30 seconds after the last one when a session is open. It asks for a work unless as many sessions of works are at work as `concurrent` says.
- `hivemind work take` asks for a work however many sessions are at work, because a person who runs it wants one now.
- The program runs on macOS and on Linux. On macOS it has the library `sysinfo` already, which reads the load. Linux gives the load in the file `/proc/loadavg`.

## Decisions

### Busy is the load of the last minute for each processor

The load counts the threads that run or wait for a processor. Divided by the number of the processors it says the same on a small computer and on a large one: from 1 on, threads wait.

Rejected:

- The share of the processors in use. It stands at 100 percent for a computer with a little too much to do and for one with ten times too much, and it has to be measured over some time, which a round would wait for.
- The load of the last five minutes. A computer that got free would stay busy for minutes, and one that got busy would go on taking works.
- A look at the names of the programs that run, such as a test. It knows only what somebody listed.

Cost: on Linux the load also counts threads that wait for a disk.

### The limit is a setting with a value of its own

`load` is 2 when the file does not name it. On a computer with 10 processors on which several sessions ran tests, the load for a processor was read 35 times, every 30 seconds, on 2026-12-31. It was between 1.6 and 17.4, and below 2 in the 3 readings of a pause of the tests. From 1 on threads wait, and at 2 each processor has as much waiting as it does.

A limit without a setting was rejected. A person who wants the computer to take works beside heavy work could not say so. The tests of the program run on computers that are busy with these tests, and each round of a test would then ask for nothing.

The value is a whole number of at least 1, as that of `concurrent` is. A limit below 1 would call a computer busy that has room.

### A round looks before it asks

The look stands where the count of the sessions at work stands: the round tells each step that waits first, and asks for no work after it. A busy computer is no failure of the round, so the pause stays at 30 seconds unless the round failed for another reason.

When both hold, enough sessions at work and a busy computer, the round names both, because each of them alone keeps it from asking.

### A load that cannot be read counts as none

A round then asks as it did before this unit. To ask for nothing was rejected: a computer whose load cannot be read would never take a work, and nothing would be wrong with it.

## Scenario review

2 requirements and 17 scenarios were searched, those of the settings for the key `load` alone. The run returned 14 clauses, 6 that no scenario showed or that the scenarios showed in part, and 2 behaviors. It read the specs and ran nothing.

Ended: 2026-12-31T02:03:54Z

Cut:

- "`load` says from when the computer is busy" was an added requirement of `settings-of-a-computer`. It was taken out, because the requirement on the settings file says that the file holds the keys of its table and no other. Its two scenarios stand under that requirement, whose table got the row `load`.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `load` of the settings decides, and not a fixed 2 | | "The edge of the load" with 3, "The lowest load" |
| The load is that of the last minute | | "The load that the operating system gives" |
| The load is the one that the operating system gives | | "The load that the operating system gives" |
| A round tells each step that waits | | "Steps wait while the computer is busy" with three steps of two works |
| A whole number from 1 to 1000 | | "The lowest load", "A load of another form" with a negative number and `null` |
| A round in which the server did not take a step does not count as failed while the computer is busy | "A round does not fail because the computer is busy", in place of "Such a round did not fail" | "The server is away while the computer is busy" |
| What is kept of the round names the word `load` and not its value | "names the load of a processor and the value of `load`" | "The edge of the load" |

Asked:

- none

Dropped:

- none

Not searched: the scenarios and the two sentences that this review added.
