# Design

## Context

- `units/filed/2026-12-30-let-go-of-the-works-of-a-left-session/design.md` has the leaving at the reason `prompt_input_exit`. It names the archive of a session through a bridge as a later unit.
- What an archive does was measured on 2026-12-12 with Claude Code 2.1.345 on macOS, with three sessions through a bridge that were archived. The hooks of `SessionEnd` ran, with the reason `other`. The process of the session was gone 0.6 seconds after them. One process `claude` was the parent of each of seven sessions through the bridge, and lived through each archive.
- The program that `hivemind` replaced let go of the works of an archived session on that ground: the bridge was still running at the look after the one that found the session gone. A trial with a real archive showed it work.
- Not measured: a version of Claude Code after 2.1.345, how long a bridge lives after its sessions when it is stopped, and whether a session that is taken out of the archive has the id that it had.

The levels are the architecture level, for what the hook and the companion are to each other, and the code level.

## Decisions

### A bridge that still runs after its session tells an archive from a stop

Reason: an archive ends one session, and a stop of the bridge ends each of them. What runs after the session tells the two apart, and asks no service.

Rejected:

- Each end of a session through a bridge with `other` is a leaving. Each stop of the bridge, such as at a start of the computer, would let go of the works of every session, which then come back.
- Asking the service of the sessions whether this one is archived. Nothing was found that gives a hook a way to ask it.
- To leave it. The works of an archived session stay held until a person names each.

Cost: an end that the bridge gives one session for another reason lets go of its works too. None was seen. The session is told so at its next start, with the commands that claim the works again.

### The companion judges, at the look after the one that found the process gone

Reason: at the end itself the bridge is there in both cases, so the hook cannot tell them apart. The companion is there after the session, and looks already. A bridge that is stopped ends its sessions before itself, so the first look can come between the two. One more look gives it 10 seconds at least.

Rejected: a process of its own that the hook starts for this. It would be one more kind of process beside the companion, with a lock and an end of its own.

Cost: a session that has no companion, because it was stopped, keeps its works, as today.

### The companion knows the bridge from its own beginning

It reads the parent of the process of the session when it begins, and keeps it with the moment at which it began.

Reason: at that time the bridge is there. When a bridge ends first, the operating system gives the session another parent, the process 1 or on Linux one of the person's, and that one goes on running. Read at the end, it would pass for a bridge.

### The hook tells the companion by a note, and the note is a file for the process

Reason: the reason of the end is known to the hook alone, and a process that is killed brings none. The file has the name of the process, so the companion finds it without a search. It holds the id, because a `/clear` gives the process another session.

Rejected: a note in `~/.hivemind/cleared`. The next `/clear` in another window takes notes there away whose process is gone, and that can be within the 10 seconds. A following could name such a session too.

Cost: a note stays when the computer is turned off within the 20 seconds. It goes when that session begins again. Otherwise it stays, a file of less than 200 bytes that does nothing.

### The start of a session takes its note away first

Reason: a session that is taken out of the archive at once would otherwise be told that it holds its works, and lose them seconds later.

What remains: a start between the companion's reading of the note and its request loses the works. The start asks the server for the works after that, or right before; in the second case the next command of the session says that it does not hold them.

### The leaving is sent once, and its failure is not said

Reason: it is the rule of the leaving at the prompt, and here nobody is there who reads a line. An archive reaches the computer over the network, so the network is there.

### The sessions before a `/clear` that stayed behind go with it

Reason: the person put the window away as a whole, as with an end at the prompt. The companion calls what the hook calls.

## Beside the requests

- The sign `gone` goes first, at the first look, and the leaving after it. At an end at the prompt they come the other way round. Each says a thing of its own to the server.
- `take`, `remind` and `signs` do not turn the leaving off, as at the prompt.
- When `hivemind hook remove` ended the companions within the 10 seconds, nothing is sent.
- A session that is open in a second process is told as left when one of the two is archived. The hook does the same at an end at the prompt of one of the two.

## Scenario review

One run searched 9 requirements. It returned 45 clauses, 16 of them not shown or shown in part, and 6 behaviors that every scenario passed.

Ended: 2026-12-31T06:27:56Z

Cut:

- Nothing was cut.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The leaving names the session of the note, where the companion began under an earlier one | | "An archive after a `/clear`" |
| The sessions before a `/clear` go in the order of the hook, their notes stay, and a leaving that was refused holds none of them back | | "An archive after two `/clear` that did not go through" |
| Once, whatever the server answers, for a server that does not answer | | "The leaving of an archived session is not taken" |
| Nothing is said of it, now "keeps nothing on the computer of what became of it" | | "The leaving of an archived session is not taken" |
| The note holds nothing else | | "What a note of an end holds" |
| No note at `prompt_input_exit` | | "Ends without a note" |
| The note goes at each start, and before the server is asked. The exception for `/clear` was taken out, because nothing needs it | | "Whatever brought the start", "A session that comes back at once" |
| The works of any other end stay held | | "A terminal that was closed" |
| The hook writes the note and nothing else | | "An end through a bridge" |
| The companion does what the spec of the leaving says after its last look | | "The session ends with a note of its end" |
| No sign is sent after the look that found the process gone | | "The end of a process that has a note" |
| The leaving comes later than 20 seconds after the end, in a round or while the server does not take the sign of the end | None. The proposal says now when it comes later | None |

Asked: none. The behaviors that nothing written settled are details of one request, and the design and the costs of the proposal decide them.

Dropped:

- "The bridge is the process that was the parent of the one of the session when the companion began": shown by "The bridge ends before its session" of the next requirement.
- "A companion looks when it begins, and then every 10 seconds": the sentence and its scenarios are those of the main spec.
- An archive right before a stop of the bridge keeps the works: the requirement on a stopped bridge allows it, and the costs of the proposal name it.
- A companion of an earlier version reads no note, and a start in the second of the leaving can be told works that go: the costs of the proposal name both.

Not searched: the scenarios and the sentences of the table.

## What was not run

An archive of a real session was not tried with this change. The trial of 2026-12-12 with the earlier program is what the choice stands on.
