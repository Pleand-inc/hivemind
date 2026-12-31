# Append a part to a work

## Why

A work of the record can gather things of one kind that several sessions meet, one part a thing, while nobody holds it. A session that wants to put one more thing there has to claim the work, give `hivemind work request` each of its parts again with the new one behind them, and release it. A part that is mistyped or forgotten on the way is lost for the session that wrote it, and a session that stops in the middle leaves the work held.

## What Changes

- **`hivemind work append <name> --part <text>` writes one part or more behind those that a work has.** Each part that is there keeps its text, its place and its mark, and every other value of the work stays as it was.
- **It works for a work that nobody holds and for one that the session holds.** The holder afterwards is the one of before: a work that nobody held is held by nobody, and one that the session held is still held by it. For a work of another session it writes nothing and says who holds it.
- **A part that the work has already is not written a second time.** That is no failure, so the same command can be run again.
- **When only some of it was done, the command says what.** It says what is written, what is not known, whether the session may hold a work that it did not hold before, and the command that settles that.

## What it costs

- The command is up to four requests, each with up to 10 seconds, where `hivemind work request` is one.
- While it runs, the session holds the work. Another session that appends to the same work in that moment is told that the work is held, and runs its command again.
- A server marks a work that was let go of because its person left the session, so that the session can claim it again when it goes on. The mark holds as long as nothing else happens to the work. An append is something else, so that session is not told of the work after it. The work stays in the list.
- Two of these commands that one session runs at the same moment for one work can lose a part of one of them: each writes the whole list that it read. `README.md` says to give the parts in one command.

## Not in this change

- a change of a server. The requests are those that a server of the record answers already
- waiting until another session lets go of the work
- taking out or rewording one part
- a word to the terminal: the session is not at the work to which it appends

## Capabilities

### Modified Capabilities

- `holding-work`: the command, what it prints and how it ends.
- `requests-to-the-server`: which requests an `append` is, and in which order.
- `telling-a-terminal-the-work`: that `append` tells the terminal nothing.

## Impact

- `crates/hivemind`: one command, and one module that sends its requests one after another.
- `README.md`: the command and what to know of it.
- A server: nothing.
