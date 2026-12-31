# Design

## Context

- `units/filed/2026-12-30-let-go-of-the-works-of-a-left-session/design.md` has the leaving: the hook tells it at the end with the reason `prompt_input_exit`, once, while the person waits 5 seconds at most.
- `units/filed/2026-12-30-pass-on-the-works-after-a-clear/design.md` has the following and the notes. It names "a leaving that lets go of what was not passed on" as a later unit, for which the notes of the window are ready.
- A note goes when the server took the following for each place, or refused it with 409. So a note that is there at an end stands for a session whose works did not pass on, or of which nobody knows whether they did.

The levels are the architecture level, for what the hook and the server are to each other, the code level, and the content level, for the line that the person reads.

## Decisions

### Each session that stayed behind gets a leaving of its own

The hook sends the request that it has, once for the session that the person left and once for each session of a note of the same process.

Reason: the server needs nothing new. It takes a leaving of a session that holds nothing and changes nothing, so it does no harm when the works had passed on after all and only the answer was lost. Each session keeps the mark on its own works: when a person resumes the earlier conversation, its start names the works with the commands that claim them again.

Rejected:

- A following first and one leaving after it. It is two requests whatever the number of sessions, and the marks go to the last session. But the leaving of the session that the person left has to wait for an answer that failed before, and the works stay with that session when the time is over between the two.
- One request with a list of sessions. A server has to learn it, for a case that seldom has more than one.
- To leave it. The works stay held by a session that nobody goes on with, until a person names each.

### The session that the person left goes first, then the one that was cleared last

Reason: a window in which each `/clear` went through is the usual one, and its end is as fast as before. When the time is over, what is missing is the session that is the longest gone.

### All leavings of one end share the 5 seconds

Reason: the person waits at the terminal, and Claude Code ends the hook after 10 seconds. A second wait of 5 seconds would reach that end, and nobody would read what happened.

Each is sent also when the one before was not taken. A server that is away refuses fast or uses up the time, and one that answers 500 for one session can take the next.

A leaving for which no time is left is not begun. The line speaks of it as of one that got no answer, with the 5 seconds that were over. Reason: for the person it is the same: whether the works are held is to be looked up, and the same act helps.

### The line names the earlier sessions, and gives one cause

| Not taken | The line speaks of |
| --- | --- |
| The leaving of this session alone | `this session`, word for word as before |
| Those of earlier ones | `f06b9564, before `/clear`,` |
| Both | `this session and of f06b9564, before `/clear`,` |

Reason: the person can resume a session by its id, and `hivemind work list` prints a holder by the same eight characters. The first cause stands for all, because one line under `failed` is what the person reads at an end, and causes that differ within 5 seconds of one server are rare.

When the computer could not send any, the line is the one from before and speaks of this session. The person has to mend the settings or the key then, and the start after the `/clear` has named the earlier session already.

A 404 stays silent, for this session and for each earlier one, and is no cause of a line on another. Reason: it says that the server knows no leavings, and nothing that a person can mend.

### Nothing is said of a session that the hook does not find

Notes that cannot be read, and those beyond the 50 that were cleared last, leave the works held without a word.

Reason: the start after each `/clear` has named the session whose works stayed behind, with the way to take them over. At the end the hook has only the note to go by, and one that it cannot read names no session.

Rejected: a line that says that notes could not be read. A person who leaves can do nothing with it there.

### The notes stay

Reason: the end keeps to what the filed design has: it writes and removes nothing. The process of the notes is gone right after, and the first `/clear` on the computer after that takes them away.

Cost: when the process goes on after such an end, which was not seen, the next following names sessions that hold nothing.

### Two acts at the same moment

| Beside the leaving of an earlier session S | What holds afterwards |
| --- | --- |
| The hook of the last start still waits for its following, which names S | When the leaving comes first, the following finds nothing to pass on. When it comes second, S holds nothing. The later session was left right before and can hold the works then, as after each following that the computer gave up |
| S was resumed at another terminal | That start took the note away before anything else. A resume within the seconds of the end loses its works, and its next command says so |
| Another session claims or takes over a work of S | As the filed design of the leaving has it |

No model: the hook adds no state and no order beside those of the filed designs. It reads notes at the one moment after which their process is gone.

## Scenario review

One run searched 5 requirements. It returned 30 clauses, 7 of them not shown or shown in part under their own requirement, and 4 behaviors that every scenario passed.

Ended: 2026-12-31T05:40:52Z

Cut:

- "Earlier sessions while the server does not answer" was reworded: it names a second case, in which the first leaving is taken after 2 seconds, because a wait that begins anew for each leaving passes the first case.
- "The computer cannot send it after a `/clear`" was written, because the clause that the line speaks of this session alone when nothing was begun had no scenario.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Each is sent also when the one before was not taken, for an earlier session | | "Leavings that are not taken" |
| The notes stay as they are, after a leaving that was not taken | | "Leavings that are not taken" |
| The line leaves out an earlier session whose leaving was taken | | "An earlier session alone" |
| The line names an earlier session whose leaving was not begun | | "Earlier sessions while the server does not answer" |
| A 404 to one leaving says nothing of the others | | "One leaving that gets a 404" |
| The request of an earlier session has the headers of a `PATCH` and holds nothing of the computer | | "A person leaves after a `/clear` that passed nothing on" |
| The line about the last session alone has other words than before | The proposal: "When it is about the last session alone it is the line from before" | "This session alone" |
| Notes that cannot be read are passed over without a word | None. The decision "Nothing is said of a session that the hook does not find" allows it | "Notes that cannot be read" |
| The sessions beyond the 50 are passed over without a word | None. The same decision allows it | "More notes than 50" |
| A session that got a 404 is named, or its 404 is the cause | The sentence that was added to "Nothing is said where no work can be held" | "One leaving that gets a 404" |

Asked: none. The three behaviors that nothing written settled are details of one line at an end, and the design decides them.

Dropped:

- "or one that was cleared before it in the same window and whose works did not pass on": shown by "Works that passed on" and "A note of another window" of the spec `leaving-a-session`.

Not searched: the scenarios and the sentences of the table.
