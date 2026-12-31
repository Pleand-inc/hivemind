# Show the newest commit of a branch

## Why

A program on a computer that follows a branch of a remote repository, such as one that keeps the instructions of open sessions up to date, learns of a new commit only by fetching from the remote again and again. A server can be told of each merge by the host of the repository. With one command that asks the server, such a program fetches only when there is something to fetch.

## What Changes

- **`hivemind branch show <owner>/<repository> <branch>` prints the newest commit that the server knows of a branch**, one line and nothing else, so that a script reads it.
- **When the server knows none, the command says so and ends with 1.** So it does without settings, without a key and without an answer. A script then does what it did without the command.

## What it costs

- A server needs one more address, `GET /repositories/<owner>/<repository>/branches/<branch>`. One that has none answers with 404, which reads as a branch that it does not know.

## Not in this change

- a companion that asks by itself, and a notice to a session
- a fetch, or any other act on a checkout
- a branch of which the server knows more than its newest commit

## Capabilities

### New Capabilities

- `showing-the-newest-commit-of-a-branch`: the command and what it prints.

### Modified Capabilities

- `requests-to-the-server`: the request and its answer.

## Impact

- `crates/hivemind`: one command and one request.
- `README.md`: the command. The address that a server needs for it stands in the spec, as the other addresses do.
