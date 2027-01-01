# Merge only when the work says so

## Why

The text of the start tells every session not to merge, whatever its work asks. A server can hand over a work whose own instructions say to merge, such as one that mends what an earlier check found and that nobody waits for. Its session then has two texts that contradict each other. It follows the text of the start and leaves the pull request open, and the mending waits until somebody finds it.

This happened twice. One session told its work as failed for it. In the other case the pull request stood open for seven hours with its checks passed.

## What Changes

- **A session merges when the instructions of its work tell it to.** The text of the start says so, and says that it allows that merge.
- **Without such an instruction a session still stops at the open pull request.**
- **A request that the work quotes is no instruction to merge.** A server can put the words of a person in quotation marks into a work, and those words alone do not lead to a merge. The server sees to it that a quotation mark inside them does not end the quotation, such as by writing them as a string of JSON.

## What it costs

- Who can hand over a work can have its session merge, by writing the merge into the work.
- Nothing enforces the sentence, as before. A branch rule of the repository of the work can.

## Not in this change

- a setting by which the owner of a computer forbids every merge
- a step that tells the server of a merge

## Capabilities

### Modified Capabilities

- `sessions-of-a-work`: what the text of the start says of a merge.

## Impact

- `crates/hivemind`: the text of the start.
- A server: nothing. A work that says nothing of a merge is done as before.
