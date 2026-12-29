# Keep the request of a work

## Why

A person asks a session for five things. The session does the first one and says that it is finished. The record of works does not show that four are missing: it holds what the work is, in the words of the session, and how far it is. Each note of how far it is replaces the one before. Nothing in it says what was asked.

A session that goes on with a work of another one, or with its own after a pause, reads the same record. It learns what the last session wanted to do next, and not what the person wanted.

## What Changes

A work can hold its **request**: what a person asked for, in the words of the person. The request can have **parts**, one for each thing that it asks for, and each part is done or not done. A session writes them with these commands:

| Command | What it does |
| --- | --- |
| `hivemind work start <name> --what <text> --request <text> --part <text> --part <text>` | Begins a work with its request and the parts of it |
| `hivemind work open <name> --what <text> --request <text> --part <text>` | Writes a work down for another session, with the same |
| `hivemind work request <name> --request <text> --part <text>` | Writes the request, the whole list of parts, or both, in place of what the work has |
| `hivemind work tick <name> <number>` | Marks one part as done |
| `hivemind work untick <name> <number>` | Marks one part as not done |

- `--request` and `--part` can be left out at `start` and `open`, and a work without a request is written and printed as before. `--part` can stand several times. At `start` and `open` it stands only beside `--request`.
- A part that a new list holds with the same text stays done.
- No other command changes the request or a part. A note of how far the work is leaves them as they are.
- `hivemind work list`, and each command that prints the work, give the request before what the sessions wrote of the work, and under it each part with its number and whether it is done.
- `hivemind work complete` ends a work also while parts are not done. It then says how many are not done, and that what is left goes on as a work of another name, in the same place and with the words that asked for it.
- `hivemind work start` of a work that the session holds already changes nothing, as before. When the record does not hold the request that the command was given, the command says so.
- The server keeps the request and the parts and decides what becomes of them. The computer sends one request over HTTPS for each command and prints the answer. It says that something was written only when the answer shows it.
- The spec `requests-to-the-server` holds the three new requests and the new fields, so that a person who writes a server reads them there.

## What it costs

- The words of a person leave the computer, and not only those of a session. Whoever may read the work at the server can read them. `hivemind` looks for no password in them.
- Nobody checks that the words are those of the person. A session can write its own summary in their place, choose the parts badly, or mark a part as done that is not.
- To add one part a session gives the whole list again. A part whose text changed on the way counts as a new one that is not done. The list can show a long text shortened, with `…` at its end, and `hivemind work claim` of a work that the session holds prints it whole.
- An entry of the list gets longer by a line for the request and one for each part.
- With a server that keeps no requests, `start` and `open` write the work without its request and say so. `request`, `tick` and `untick` say that nothing is known.

## What speaks against it

- `--what` and `--next` could hold the same words. Both are texts of the session, and a note replaces `--next`. That is how what was asked gets lost today.

## Not in this change

- Taking over a work that another session holds, with the words in which a person asked for it: `hivemind work claim <name> --said <words>`. It is the unit after this one. The two stand apart: this unit adds two values and a list with numbers to a work that the session holds, and that one a right over the work of another session, with a reader of what the person wrote in the session. Neither needs the other.
- telling a session at its start which works it holds, with their requests
- a request that a person writes or changes on a web
- what the server keeps, whom it shows it to, and how it decides
- a release

## Capabilities

### Modified Capabilities

- `holding-work`: the three commands, the two options at `start` and `open`, what an entry prints of a request, and what `start`, `open` and `complete` say of it.
- `requests-to-the-server`: the requests of the three commands, the fields for the request and its parts, two words of a refusal, and what a server does with them.

## Impact

- `crates/hivemind`: the words of the commands, the requests and answers of the record, and what is printed.
- `README.md`: the section on the record of works, with the three commands and with whose words the server gets.
