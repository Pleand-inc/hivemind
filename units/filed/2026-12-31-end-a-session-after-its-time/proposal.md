# End a session after its time

## Why

A session that `hivemind` started goes on until it ends itself or a person ends it. A server can hand over a work that nobody waits for at a keyboard, such as one that a program made. When its session goes wrong, by trying the same mending again and again, nothing ends it, and it uses the account of the person until somebody looks.

The server knows which work may take how long, and only the computer can end the session.

## What Changes

- **A server can say how long the session of a work may live.** The answer that gives a work holds `endsAfterSeconds`. A work without it has no such time, as before.
- **The watcher ends the session at that time.** It runs the program that the new key `stop` of the settings names, which is `claude stop`, with the id of the session. The server then hears of the end as of every other: `session-ended` when the session told no end of its work.

## What it costs

- The session is ended in the middle of what it does. What it did not commit stays in its folder, and its conversation can be opened again.
- The time counts by the clock of the day. A computer that slept for an hour ends a session of an hour when it wakes.
- A session that a person took over at the terminal is ended too, and so is one that a person opens again within the half minute in which its watcher still looks for it.
- A session whose watcher is gone goes on until a run starts its watcher again. Where the computer takes no work, or the session told the end of its work, no run does.

## Not in this change

- a word to the session before its time is over
- a limit of what a session uses other than time

## Capabilities

### Modified Capabilities

- `requests-to-the-server`: the field `endsAfterSeconds` of a work.
- `watching-a-session`: the end of a session whose time is over.
- `settings-of-a-computer`: the key `stop`.

## Impact

- `crates/hivemind`: the form of a work, the record of a work, the watcher and the settings.
- A server: nothing, unless it sends the field. An earlier `hivemind` passes over the field and ends no session.
