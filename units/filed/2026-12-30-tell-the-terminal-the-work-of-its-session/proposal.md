# Tell the terminal the work of its session

## Why

A person has several sessions open, each in a tab, and looks for the one that is at a piece of work. A terminal can list its tabs, and hanji shows in each row what was asked in the tab and where the work is done. By itself it knows the first prompt and the folder. The first prompt of a session that goes on with a work can be `go on`, and a session at its second work still has the prompt of the first.

The record of works holds what the person asked for with a work, and the name of the work. `hivemind` has both in hand when a session begins a work or is told its works. hanji has a command that takes these two texts, and nothing in `hivemind` calls it.

## What Changes

A terminal can say by a variable of the environment which program takes the texts for it. hanji does so in each tab of an agent, with `HANJI_HOLDER`. Where that variable is there, `hivemind` runs the program and hands it two texts on its standard input:

```json
{ "asked": "Move it, and look at the phone", "place": "move-the-button" }
```

`asked` is the request of the work, or what the work is when it has no request, and `place` is its name. Two empty texts say that there is no work. hanji then shows again what it has by itself.

| When | What the terminal is told |
| --- | --- |
| After `hivemind work start`, `claim`, `request`, `tick`, `untick` and `note` | The work of the command |
| After `hivemind work release` and `complete` | No work |
| At a start of the session, also after `/clear` and a compaction, when it holds one work | That work |
| At a start, when it holds none | No work |
| At a start, when it holds several, or its works were not read | Nothing. The row stays as it is |
| When the session ends | Nothing. The row goes on saying what the tab was for |

- Only a session that a person opened tells its terminal. One that `hivemind` started for a work, a run of `claude -p` and a cloud session tell none.
- Without the variable nothing happens: no program, no further request, no output and no wait.
- Whatever becomes of a telling, the command and the start print what they print today and end with the same status. They wait for the program 1 second at most.
- The server gets no further request.
- Whoever has the hook gets this with the new version of the program and gives no command.

## What it costs

- The words of a person go to one more program. hanji keeps the first line of `asked`, up to 80 characters, on the disk with the tab, and shows it in each window on the tab, one on another device included. It does the same with the first prompt today.
- A terminal that does not answer holds each of these commands and each start back for 1 second.
- A session that gave back or ended one of several works shows its first prompt until it runs the next command on another one, or starts again.
- A session that holds several works shows the one of its last command, which can be a note on an earlier one.
- The row is true when it is told, and not between two tellings. When another session takes the work over, the row of the earlier holder shows it until that session tells again.
- When a second program tells the same terminal, such as a hook of the person, the row shows what came last.
- `hivemind` has no setting that turns off this alone. `"remind": false` ends the telling at a start, because the works are not read then.

## What speaks against it

- One terminal is known that takes these texts. In every other one this change gives nothing. It costs nothing there either.
- hanji shows the first prompt without any of this. For a session that has one work and was asked for it in its first prompt, both say the same.

## Not in this change

- a change of hanji. What this needs of it is promised in its specs
- a title of the window for a terminal without such a program
- a terminal that tells `hivemind` anything
- telling the terminal between two commands that another session took the work over
- a sign on the screen that a telling failed
- tools of agents other than Claude Code
- a release

## Capabilities

### New Capabilities

- `telling-a-terminal-the-work`: when the terminal of a session is told, what it is told, how the program of the terminal is run, which sessions tell, and what a telling that fails changes.

### Modified Capabilities

- `hook-of-claude-code`: the hook waits at a start also for the program of the terminal, for 1 second at most.

## Impact

- `crates/hivemind`: a module for the terminal of a session, the hook at a start, and the end of a command on the record.
- `README.md`: what a terminal is told, by which variable, and what hanji keeps of it.
- A server: nothing.
