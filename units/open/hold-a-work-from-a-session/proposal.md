# Hold a work from a session

## Why

`hivemind` knows only works that a person handed over on a web. Most work begins otherwise: a person opens a session of Claude Code and talks with it. Nobody else sees that this session works, on what, on which branch, and what is left when it stops. Two sessions can begin the same thing, and what a session leaves unfinished is lost with it.

A server that keeps a record of works can answer all that. A session has no way to write that record or to read it with the key of its computer.

## What Changes

A session writes and reads the record with seven commands, whether a person opened it or `hivemind` started it:

| Command | What it does |
| --- | --- |
| `hivemind work start <name> --what <text>` | Begins a work that this session holds |
| `hivemind work open <name> --what <text>` | Writes a work down for another session |
| `hivemind work claim <name>` | Takes a work that nobody holds |
| `hivemind work note <name>` with `--progress`, `--waits`, `--next`, `--branch`, `--pr` | Writes how a work of this session stands |
| `hivemind work release <name>` with `--next` or without | Gives a work back |
| `hivemind work complete <name>` | Ends a work as done |
| `hivemind work list` | Shows the works of this session, of other sessions, and those that nobody holds |

- Works that a session begins and works that a person hands over are works of one record. One that was handed over keeps the commands that it has: `take`, `show`, `link`, `complete` and `fail`, each with its identifier. `complete` is one command for both, and what follows it says which work is meant.
- The server decides everything: who holds a work, which works a session is shown, and where a work is kept. The computer sends one request over HTTPS with its key for each command, and prints the answer.
- A command says that a session holds a work only when the server said so in the answer to this command. Without a clear answer it says that nothing is known, keeps nothing for later and sends nothing again.
- The spec `requests-to-the-server` holds the two new requests, so that a person who writes a server reads them there.

## What it costs

- A command needs the server. Without it no work is begun, noted or ended, and the session has to give the command again.
- The words of a session leave the computer: the name of a work, what it is, how far it is and what is left. Whoever may read the record at the server reads them.
- `hivemind work complete` keeps its step for later when it gets an identifier, and keeps nothing when it gets a name. What it prints says which of the two happened.
- A person who opened a session sees it as `silent` in the list of others some time after its last command, although it works. A later unit brings the sign that it lives.
- When a person closes a session, its works stay held. The session has to release them before, until a later unit does it.
- Two sessions of one person are not kept apart by the computer. A program of the person can set the variable that names the session, and act for another one.
- The commands work with a server that has the record. One that has only the requests for works that were handed over answers 404, and the commands say that nothing is known.

## What speaks against it

- The record could be written by a program of its own beside `hivemind`. A computer would then have two keys, two addresses and two sets of words for one thing, and a session that `hivemind` started would have to be told both.
- A record on the disk of the computer would need no network. It would show no other computer and no person on the web who works on what, and two copies could contradict each other on who holds a work.

## Not in this change

- the request of a person in their words with its parts, and the marks for the parts that are done
- taking over a work that another session holds
- naming a place of the record when the server has more than one for a person
- telling a session at its start which works it holds
- the sign that a session lives which a person opened, letting go of its works when it was left, and following it after `/clear`
- a list of the folders of the computer that belong to no work
- what the server keeps, whom it shows it to, and how it decides
- a release

## Capabilities

### New Capabilities

- `holding-work`: the seven commands, which session they act for, what they print, and what they say when the server refuses or does not answer.

### Modified Capabilities

- `requests-to-the-server`: the request of a command, the request for the list, and their answers.
- `steps-of-a-session`: what `link` and `fail` say to the name of a work, and that `complete` takes one.

## Impact

- `crates/hivemind`: the command line, the requests, and new modules for the names, the session of a command, the answers and what is printed.
- `README.md`: a section on the seven commands, with what the words of a session show to others.
