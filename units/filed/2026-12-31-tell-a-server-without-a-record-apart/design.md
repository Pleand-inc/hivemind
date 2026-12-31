# Design

## Context

- `units/filed/` holds the design of the notice for a person. After 404 and after a redirect the notice names two remedies, because the answer did not say which of the two causes it was.
- `specs/requests-to-the-server/spec.md` gives a refusal the form `{"error":{"code","message"}}`, whose code is a word for the program.
- The spec speaks of 401 only where the computer reads it. It nowhere says when a server gives it.

The levels are the architecture level, for what the computer and the server are to each other, and the content level, for the line that the person reads.

## Decisions

### A server that keeps no record answers with 404 and the code `no-record`

Reason: 404 stays true, because nothing stands at the address of the works. The code has the form that each refusal has, so a server that writes refusals can write it, and a computer of an earlier version reads the status as before.

Rejected:

- A status of its own, such as 501. It says that the server cannot do the request yet, and the hook takes each status from 500 on for a server that is not well, about which the person can do nothing.
- 200 with three empty lists. The session would then read that nobody works on anything.
- A request that asks a server what it can do. It is one request more at each start, for one answer that the first request can give.

### The code counts at `GET /works` alone

The hook and `hivemind work list` ask with it. A command to such a server is refused with a word that the computer does not know, and prints `The server refused it with the word no-record.`

Reason: the person is told at the start of a session, before the session gives a command. A line of its own for each command would say the same once more.

The answer to a following and to a leaving stays what it is: 404 says there that the server knows none.

### The notice names one cause

| Answer | The notice |
| --- | --- |
| 404 with `no-record` | `The server at the address in <settings> keeps no record of works. Write "remind": false into that file.` |
| 404 without it, 300 to 399 | `No record of works stands at the address in <settings> (status 404). Correct "server" there.` |

Reason: the two remedies exclude each other. The line of the first case has no status, because the server said in words what is so.

Cost: a server that keeps no record and does not know the code is told as a wrong address. Its person finds the address right and has to look into the `README.md` for `remind`.

### A server gives 401 for a key that it does not know, at each address, and for nothing else

Reason: the computer tells the person after 401 to set the key anew, and that is right only when 401 has this one meaning. When a server gives 404 at one of the addresses for an unknown key, the computer gives a step or a question up that it should send again.

It stands in the part of the spec for a person who writes a server, and no scenario shows it: what a server does is nothing that a test of the computer can show. What the computer reads from 401 has its scenarios where each request has its own.

## Scenario review

One run searched 3 requirements with 15 scenarios. It returned 41 clauses, 8 of them not shown or shown in part, and 2 behaviors that every scenario passed.

Ended: 2026-12-31T05:49:30Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `hivemind work list` reads the code from no other status | | "Another answer" |
| `hivemind work list` reads it from no other code | | "Another answer" |
| An answer that is not whole in its time counts as none, with 404 too | | "An answer that is not there" |
| An answer above 1,000,000 bytes counts as another one, with 404, with the code and with a redirect too | | "An answer that is not there" |
| The cause is the one that the reminder names | | "The cause in the notice and in the reminder" |
| The notice says to correct `server` | | "No record at the address" |
| The status stands behind its sentence, after 404 and a redirect | | "No record at the address" |

Asked: none.

Dropped:

- "A server that keeps no record of works answers `GET /works` with 404 and the body" was a sentence on the server in a requirement on the computer. It stands in the Purpose now, with the other sentences on what a server does.
- A server that keeps no record and answers an unknown key with 404: the Purpose forbids it, and no test of the computer can show what a server does.
- A 404 that is too large or not whole and tells the person nothing: the requirement asks for it. The proposal said something else and was corrected.

Not searched: the scenario and the clauses of scenarios of the table.
