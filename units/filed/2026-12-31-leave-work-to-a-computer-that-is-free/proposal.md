# Leave work to a computer that is free

## Why

The companions of a computer ask for work whenever fewer sessions of works are at work than `concurrent` says. They do not look at what else the computer does. A computer on which a person runs tests or builds takes a work all the same, and both get slower: tests with a limit of time fail, and the person waits.

A server can give the work to another computer of the person, or start a session elsewhere, when nobody asks for some time. It cannot know which computer is busy, because only the computer sees that.

## What Changes

- **A round asks for no work while the computer is busy.** It tells each step that waits, as a round does while enough sessions are at work, and the next round looks again.
- **A new key `load` of the settings says from when a computer counts as busy.** It is the load of the last minute for each processor, and has a value of its own when the file does not name it.
- **`hivemind hook show` says so.** The line of the last round names the load that was read and the limit.

Nothing changes for `hivemind work take`: a person who runs it asks for a work now.

## What it costs

- A computer that is busy all day takes no work by itself, and a work waits at the server when no other computer takes it.
- The load tells of the last minute. A computer that got busy a few seconds ago can still take a work, and one that got free takes its next work up to two minutes later.

## Not in this change

- the memory, the battery and the network of the computer
- a session that is at work already when the computer gets busy

## Capabilities

### Modified Capabilities

- `asking-while-a-session-is-open`: when a round asks for no work.
- `settings-of-a-computer`: the key `load`.

## Impact

- `crates/hivemind`: one look at the load before a round asks, its notice, and the key `load`.
- A server: nothing.
