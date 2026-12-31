# Let go of the works before a clear

## Why

After `/clear` the works of a session pass on to the one that follows it in the same window. When the server did not take that request, such as while it had no answer, the works stay with the earlier session, and the hook keeps a note of it for the next `/clear`.

When the person then ends the window with `/exit`, the hook tells the server that the last session was left, and says nothing of the earlier one. Its works stay held by a session that nobody goes on with. Another session gets them only when a person names each work and has it taken over.

## What Changes

- **At the end of a window the hook also tells the leaving of each earlier session of it whose works did not pass on.** It reads them from the notes that are there already. The leaving of the last session goes first.
- **The person waits no longer than before.** All leavings of one end share the 5 seconds.
- **The line on a leaving that was not taken names the earlier sessions that it is about.** When it is about the last session alone it is the line from before.

A window in which nothing stayed behind sends the one request that it sends today.

## What it costs

- An end after a `/clear` that did not go through sends one request more for each session that stayed behind, 51 at most.
- A session that was cleared, stayed behind and is resumed later finds its works let go of. Its start names them with the commands that claim them again.

## Not in this change

- letting go of the works of an archived session that is reached through a bridge
- any end other than the one at the prompt

## Capabilities

### Modified Capabilities

- `leaving-a-session`: which sessions are told as left, the time for all of them, and the line on what was not taken.
- `requests-to-the-server`: a leaving can name a session that was cleared before the one that the person left.

## Impact

- `crates/hivemind`: the module of the leaving, and the time that its request is given.
- `README.md`: the section on leaving a session.
- A server: nothing. It gets the request that it knows.
