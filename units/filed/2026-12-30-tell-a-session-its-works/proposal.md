# Tell a session its works

## Why

A session holds a work in the record, with what a person asked for, its parts, and how far it is. Then its conversation is shortened, or its person resumes it the next day. What it knew of the work is gone or half gone, and nothing tells it that it holds one. It begins the same thing under another name, takes a first step for the whole, or leaves the work held.

A session that is new, was branched off another one or had `/clear` holds nothing, and does not know that either. Told to go on with what is left, it can take the work of another session for its own.

`hivemind work list` says all of this. A session runs it only when something makes it think of it.

## What Changes

At each start of a session the hook of `hivemind` asks the server which works the session holds, and Claude Code gives the session the answer. A start is when a session is opened, resumed or branched, after `/clear`, and after its conversation was shortened. The session reads, for example:

```
The record of works, as hivemind read it at 2026-12-30T03:12:05Z for this session. It replaces what an earlier text of this kind in this conversation says.
Held by this session:
  move-the-button
    request: Move it, and look at the phone
    part 1, done: Move it
    part 2, not done: Look at the phone
    next: Try it on a small screen
Held by other sessions: 3. Held by no session: 1. None of these is a work of this session, and `hivemind work list` prints them.
```

- A session that holds nothing is told so.
- The works of others are told as two numbers, without a name, so that no session takes one for its own.
- When the record cannot be read, the session is told that, and that it is not known which works it holds. The start goes on.
- It is told to each session that a person opened, and to one that `hivemind` started for a work that was handed over, as soon as the record on the computer names that session. The second one is also told which work that is and with which commands it reads and ends it. A run of `claude -p`, another session in the background and a cloud session are told nothing.
- Whoever has the hook already gets this with the new version of the program and gives no command. `"remind": false` in the settings of `hivemind` turns it off, and leaves the taking of work as it is.
- `hivemind hook add` says that sessions are told their works too.
- When the companion of a session did not begin, the person sees the line that says so as a notice of the hook, and no longer as a hook that failed. The session is told its works all the same.

## What it costs

- Each start of a session sends one request. The first prompt waits for the answer, at most 5 seconds more than today. A server that answers takes a moment of that, and one that is slow to wake takes a few seconds.
- The server gets the id of each session that a person opens, also of one that never uses the record.
- Each start puts a text into the conversation, two lines or more, which stays there. A person who does not use the record gets those lines too, until `remind` is `false`.
- A computer whose hook is there and whose settings or key are missing has a line on that in each session.
- A text of the record goes into a session without the session having asked for it. It is the text of a work that this session holds, written by it, by a session before it, or by whoever opened the work.
- An older program refuses settings with the key `remind`, and names the key.

## What speaks against it

- The instructions of a session, such as a `CLAUDE.md`, can tell it to run `hivemind work list` first. That holds for as long as the session thinks of it, and a shortened conversation is where it does not.
- Claude Code keeps a summary when it shortens a conversation, and the summary can name the work. It is written by the model, and does not know what the record says now.

## Not in this change

- the works that a session let go of when its person left it. `GET /works` does not give them, and `hivemind` tells the server of no leaving
- having the session after `/clear` hold the works of the one before
- a notice on the screen when the record cannot be reached
- telling a session between two starts that its work was taken over
- telling a session when it is to use the commands of the record, which stays with the instructions that a person gives
- other agents than Claude Code
- a release

## Capabilities

### New Capabilities

- `telling-a-session-its-works`: which sessions are told at a start, what they are told, how long the text can be, what stands there when the works were not read, and how a person turns it off.

### Modified Capabilities

- `hook-of-claude-code`: the hook sends one request and prints what the session is told, how long it can take, how it says that the companion did not begin, and what `hivemind hook add` says.
- `settings-of-a-computer`: the key `remind`.
- `requests-to-the-server`: when the computer asks for the list by itself, and the 5 seconds after which it gives that request up.

## Impact

- `crates/hivemind`: the hook, the reminder as a module of its own, the limit of a request, the settings.
- `README.md`: what a session is told, the key `remind`, and what the hook costs.
