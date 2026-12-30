# Tell a person what to mend for the record

## Why

A computer lost its key, or its settings hold a word that the program does not know. From then on no session on it reaches the record of works. Each one is told at its start that its works were not read, and goes on. What the sessions begin stands in no list, so another session begins the same, and the works that they held stay as they were.

The person who sits there sees nothing of it. The text for the session does not come on the screen, and of a command of the session that failed Claude Code shows that one failed, and not why. With an earlier set of commands a computer ran the sessions of a day in this way, and its person found the cause only by asking.

## What Changes

When a person opens a session and the record of works could not be read for a reason that the person has to mend, a line on the screen says so:

```
At 2026-12-30T03:12:05Z hivemind did not reach the record of works. This session does not know its works, and others do not see what it begins. The server does not take the key of this computer (status 401). Set the one that the server gave it: <a command that prints the key> | hivemind key set
```

- The line comes when the settings or the key are missing or cannot be used, when the server does not take the key, when no record stands at the address, and when `hivemind` cannot tell on the computer which session it is. It names the cause and one thing to do.
- It does not come when the server gives no answer, cannot be reached or is not well. That passes without the person, and a line at every start of a computer without a network would soon be read by nobody. The session is told it as before.
- It comes at each start until the cause is mended: when a session is opened, resumed or branched off, and after `/clear`. It does not come after a compaction, where the line of the same session stands above.
- `"remind": false` in the settings turns it off together with what the session is told. A person whose server keeps no record sets that once.
- It stops nothing. The session starts as before and is told the same as before.
- Whoever has the hook gets this with the new version of the program and gives no command.

## What it costs

- A person who knows the cause and leaves it for later reads four rows of the screen at each start until then.
- Claude Code keeps the line in the conversation. A session that is resumed after the cause was mended shows the old line again. The time in it says when it was true.
- A computer whose hook was added before its settings and its key has the line at each start until they are there or the hook is taken out.
- A server that is away for a day is not said to the person by `hivemind`. The session knows it, and `hivemind hook show` says what the last round met while the taking is on.

## What speaks against it

- The session is told already, and can say it to its person. In the case above the sessions read it at each start and went on.
- `hivemind hook show` names a key that the server does not take, while the taking is on. A person runs it only after noticing that something is wrong.

## Not in this change

- a line for a server that gives no answer, however long that lasts
- a line between two starts, such as when the key stops being taken while a session is open
- a change of what the person reads when a leaving was not told
- a promise of the server to answer 401 to a key that it does not know. The computer reads the status as HTTP has it
- a tool of another agent than Claude Code
- a release

## Capabilities

### New Capabilities

- `telling-a-person-what-to-mend`: for which causes the person gets a line, what it says, at which starts it comes, who gets it, and how it is turned off.

### Modified Capabilities

- `hook-of-claude-code`: the line on a companion that did not begin can have the new one under it, and a computer without settings gives the person a line.
- `telling-a-session-its-works`: the output of the hook can hold a line for the person when the works were not read.
- `requests-to-the-server`: what the computer reads in 401, 404 and a redirect as the answer to the hook.

## Impact

- `crates/hivemind`: the hook at a start, the input that it reads, and the sentence on a settings file that is no object.
- `README.md`: what the line on the screen says and how it is turned off.
- A server: nothing. One that answers 401 to a key that it does not know, and 404 where it keeps no record, helps the person of the computer.
