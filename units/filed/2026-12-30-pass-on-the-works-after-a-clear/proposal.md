# Pass on the works after a `/clear`

## Why

A person gives `/clear` in a session of Claude Code when its conversation has become long, and goes on in the same window, mostly with the same work. Claude Code gives the session a new id. The works that it held stay in the record with the old one, which nothing runs any more.

So the session that goes on is told that it holds nothing. Its commands on the work are refused, the work looks to others as if somebody were at it, and the person has to ask for each work by its name, to take it over from a session that was the same window a second ago.

## What Changes

After `/clear`, `hivemind` tells the server which session the new one follows, and the server makes the new one the holder of the works of the earlier one. The new session is told so at its start:

```
This session follows f06b9564 after `/clear`, and holds the works that f06b9564 held.
The record of works, as hivemind read it at 2026-12-30T03:12:05Z for this session. It replaces what an earlier text of this kind in this conversation says.
Held by this session:
  move-the-button
    request: Move it, and look at the phone
Held by other sessions: 3. Held by no session: 1. None of these is a work of this session, and `hivemind work list` prints them.
```

- It happens at `/clear` alone. A session that is branched off, resumed or shortened, and one that begins in another window, takes on nothing.
- It happens for sessions that a person opened. The works of a session that `hivemind` started for a work stay with it.
- When the server did not pass the works on, the new session is told that and why, with the name of the earlier session and the command with which it takes a work over when the person asks for it by its name. The next `/clear` in that window tries again, unless the server refused it with 409: a refusal does not change when it is asked again, so these sessions are named no more.
- The terminal shows the work that passed on, when it is one that `hivemind` tells the work of its session.
- When more than 50 sessions of a window wait for their works to be passed on, the 50 that were cleared last go first, and the others with a later `/clear`.
- When `/clear` is given twice in a row, the last session holds the works, also when the start of the one in between was cut off.
- A cleared session that is resumed keeps what was not passed on. What was passed on stays with the later session.
- The record keeps that the work was passed on, from which session to which, apart from a taking over for the words of a person. No command for a person or a session passes a work on: the hook does, when it is run as Claude Code runs it at `/clear`.
- Whoever has the hook at both events gets this with the new version of the program and gives no command.

## What it costs

- A person who gives `/clear` to begin something else has a session that holds works which it will not do. It is told where they come from, and gives them back with `hivemind work release`.
- A person who goes back to the cleared conversation finds its works with the later session, and asks for them by their names.
- One earlier session for which the server refuses the request with 409 holds back the works of the others that the same request names. The session after `/clear` is told so once, and the person asks for these works by their names.
- `hivemind` keeps the id of a cleared session on the computer until the server has taken or refused the request at the start of the next one, and as long as the process of the window lives when it did neither. When that process is gone, the file stays until the next `/clear` in any window.
- A server that does not know the request gets one request more at each `/clear`, and the session after it reads a line on it each time.
- When the person ends the session while its start still waits for the server, the works can stay held by the cleared one. Nobody is told.

## What speaks against it

- The way back exists: the person asks for the work by its name, and the session takes it over. It needs one request of the person for each work and each `/clear`, and it is made for a work that somebody else can still be at.
- `hivemind` has kept nothing between two runs of its hook so far. This adds a small file, and the orders in which two hooks can write and read it.

## Not in this change

- the part of the server: until it knows the request, the works stay with the earlier session as today
- passing works back when a person goes from the later session to the earlier one with `/resume`
- letting go of the works of an earlier session when the person leaves the later one before they were passed on
- the works that the session of a handed-over work holds beside that work
- telling the session after `/clear` in the window of a handed-over work what that work asks
- other agents than Claude Code
- a release

## Capabilities

### New Capabilities

- `following-a-cleared-session`: which session follows which, what the computer keeps for it and for how long, and what the later session is told when the works were passed on and when they were not.

### Modified Capabilities

- `requests-to-the-server`: the request `POST /sessions/<session>/follow`, its answers, and what a server does with it.
- `telling-a-session-its-works`: after `/clear` the list of works comes with the answer to that request.
- `hook-of-claude-code`: the 5 seconds for the server hold for that request and a `GET /works` after it together, and the 1 second for the terminal comes after them.
- `leaving-a-session`: an end with `clear` leaves a note on the computer.

## Impact

- `crates/hivemind`: the hook at both events, a module for the notes, one request more, two lines more of the reminder.
- `models/following.qnt` and the job `model` of the checks.
- `README.md`: what happens to the works after `/clear`, and what is kept on the computer and leaves it.
- A server: one request more to answer. One from before this change goes on as it is.
