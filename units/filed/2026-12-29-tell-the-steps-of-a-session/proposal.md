# Tell the steps of a session

## Why

A person hands work over on a web, and `hivemind` starts a session for it on a computer of theirs. The server learns whether the session was started, and after that it hears nothing of the work. The person on the web cannot see that a pull request waits for them, or that the work ended, unless they look at the computer or at the code host.

## What Changes

- The session tells the later steps of its work with three commands of `hivemind`:

| Command | What the server hears |
| --- | --- |
| `hivemind work link <identifier> <address>` | The session opened the pull request at this address |
| `hivemind work complete <identifier>` | The session did what the work asks, and the work ended |
| `hivemind work fail <identifier>` | The session did not do what the work asks, and the work ended |

- The text that starts a session names these commands.
- `hivemind` reads the key and sends the request. The session gets the key from no command, and it writes no request.
- A command keeps its step in the record of the work before it sends it. A step that the server did not get is sent again by the next command that tells a step of that work, and by the next `hivemind work take` while the taking is on.
- The steps of one work reach the server in the order in which the commands kept them. The end is the last one.
- The address of a pull request is the one text of a session that goes to the server. It has a form without a user, a password, a query or a fragment, and it names no folder and no computer in the network of the person. An address of another form is not sent.
- The spec `requests-to-the-server` holds the new steps, so that a person who writes a server reads them there.

## What it costs

- The steps are the words of the session. `hivemind` opens no pull request and looks at no work, so `work-completed` says that the session holds the work for done, and an address can be that of another pull request.
- Any program of the person can run the commands for any work that the computer took. A session can tell a step of the work of another session.
- A process that reads the key now runs below the session, where before only `hivemind work take` read it. The session could read the file of the key already.
- A session that ends without telling it leaves the work on the web as started. Nothing on the computer notices.
- A person on the web sees that a work failed and not why. The session on the computer holds the reason.
- `hivemind work take` and the commands wait for each other, for up to 60 seconds. After that a command keeps nothing and asks to be run again, and a session that does not do so has told nothing.
- The path of an address can hold any words. The form keeps out mistakes, and not a session that wants to send something.

## What speaks against it

- The server could learn of a pull request from the code host, by a webhook. It would need access to each repository in which a session works, and it would have to find out which work a pull request belongs to. It would hear nothing of a work that ends without a pull request.
- `hivemind` could watch the session and tell its end by itself. Each agent shows its sessions in another way, and a session that waits for a person looks like one that is done.

## Not in this change

- the renewal of a hold, and what becomes of a work when its computer dies
- the enrolling of a computer at a server
- a release, and a program that stays up and asks again and again
- a question of a session to the person, and the answer from the web
- a word on why a work failed
- a step for a merge: a session that was started without a person does not merge
- the removal of the text of a work from the computer after its end

## Capabilities

### New Capabilities

- `steps-of-a-session`: `hivemind work link`, `hivemind work complete` and `hivemind work fail`, what they keep, what they refuse and how they end.

### Modified Capabilities

- `requests-to-the-server`: three further steps, their order, and the form of the address of a pull request.
- `taking-work`: a run tells each step that waits, and waits itself while a command tells one.
- `sessions-of-a-work`: the text of the start names the commands, and the key stands in none of their outputs.

## Impact

- `crates/hivemind`: the command line, the record, the requests, the text of the start, the run, and a new module for the commands.
- `models/`: a second model, of the telling.
- `.github/workflows/checks.yml`: the second model.
- `README.md`: the three commands.
