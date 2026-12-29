# Let go of the works of a left session

## Why

A session holds a work in the record until it gives the work back, completes it, or another session takes it over. Its person ends the session with `/exit` and goes home. The work stays held by a session that nobody sits at.

The next session that is to go on with it is refused. Its person has to ask for the work by its name, for each work that a session was left with, and nobody can tell from the list which held works are being worked on.

## What Changes

When a person leaves a session of Claude Code at its prompt, with `/exit` or with Ctrl+C or Ctrl+D pressed twice, `hivemind` tells the server. The server lets go of the works that the session holds, and any session can claim them.

When the person resumes the session, it is told at its start which works these were, and with which command it holds each again:

```
Held by this session:
  none
Let go of when the person left this session, and held by no session now. A claim holds one again:
  hivemind work claim move-the-button
Held by other sessions: 3. Held by no session, beside the ones above: 1. None of these is a work of this session, and `hivemind work list` prints them.
```

- The session does not hold them again by itself. Another one can have claimed them meanwhile, and then they are not in that list.
- A terminal that was closed, a process that was killed, `/clear`, and a computer that sleeps or is turned off let go of nothing. They do not say that somebody gave the work up. Such a work stays held until its session goes on with it, or another one takes it over for the words of a person.
- When the server could not be told, the person reads that at the terminal after the session ended. The works then can stay held, and nothing tells the server later.
- `hivemind` tells it for sessions that a person opened. The end of a session that `hivemind` started for a work that was handed over is told as before.
- Whoever has the hook gives `hivemind hook add` once more. Claude Code runs a hook at the end of a session only where its settings name one, and `hivemind hook show` says whether it is there.

## What it costs

- The terminal comes back when the server has answered. That is the time of one request, and the server has 5 seconds for it at most.
- The server gets one request for each session that a person leaves, also for one that never used the record, because the computer does not know what a session holds.
- Without a network, a person who leaves a session reads a line on it each time.
- A person who leaves a session and resumes it a minute later finds its works let go of. The session has to claim them, and another one can have been faster.
- A session that is open at two terminals and is left at one of them lets go of its works, although it goes on at the other.
- After `/background` the session goes on under a new id, and its works were let go of. The new session is told nothing of them, and claims them with a command of its own.

## What speaks against it

- A session can give its works back with `hivemind work release` before its person leaves. That holds when somebody thinks of it, and at `/exit` nobody asks the session any more.
- Taking a work over for the words of a person works already. It needs the name of each work, and it is meant for a work that somebody else can still be at.

## Not in this change

- the part of the server: until it knows a leaving, it answers 404, and everything is as before. A server that answers another status there has to know leavings before a person gives `hivemind hook add` again
- having the session after `/clear` hold the works of the one before
- a session that is reached through a bridge and is archived there
- what becomes of the works that the session of a handed-over work holds beside that work when it ends
- a mark in `hivemind work list` for the works that were let go of
- other agents than Claude Code
- a release

## Capabilities

### New Capabilities

- `leaving-a-session`: at which end of which session the server is told, how long the person waits, and what the person reads when it could not be told.

### Modified Capabilities

- `hook-of-claude-code`: `hivemind hook add` puts the hook under `SessionEnd` too, the hook reads which event brought it, and `hivemind hook show` has the line `leaving`.
- `telling-a-session-its-works`: the works that were let go of, with the command that claims each.
- `requests-to-the-server`: the request `POST /sessions/<session>/leave`, what a server does with it, and the field `wasYours` in `GET /works`.

## Impact

- `crates/hivemind`: the hook, its place in the settings of Claude Code, the request, the reminder.
- `README.md`: what happens to the works of a session that is left, and that `hivemind hook add` is given once more.
- A server: one request more to answer, and one field in the list. A server from before this change goes on as it is.
