# Add a work with the common verb

## Why

The programs that a session uses beside each other have common words for the common acts: `add` makes a thing, `list` and `show` read, and `remove` ends one. `hivemind hook add` and `hivemind work list` follow them. `hivemind work open` makes a work and has a word of its own, so a session that knows the common words has to look it up.

## What Changes

- **The command is `hivemind work add`.** It takes the words of `hivemind work open`, sends the same request, prints the same and ends with the same status. The help, the usage lines, the messages and `README.md` name `add` alone.
- **`hivemind work open` goes on to work.** It does what `add` does. The help does not show it, and when its words cannot be read, the usage names `add`.

## What it costs

- The released versions up to 0.3.0 do not know `add`. A guide that names `add` fails on a computer with such a version, while `open` works with the later ones too.

## Not in this change

- the requests to the server. `open` stays the name of an act and of a state there.
- `start`, `claim`, `request`, `tick`, `untick`, `note`, `release` and `complete`. None of the common words says what they do.
- an end of `hivemind work open`. No time is set for one.

## Capabilities

### Modified Capabilities

- `holding-work`: the name of the command, and what becomes of the earlier one.
- `telling-a-terminal-the-work`: the name of the command in one scenario.

## Impact

- `crates/hivemind`: the words of the command line, the usage, and the two messages that name the command.
- `README.md`: the row of the command.
- A server: nothing.
