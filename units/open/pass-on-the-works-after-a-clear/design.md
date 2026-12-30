# Design

## Context

A work of the record is held by a session, under the id that Claude Code gave it. `/clear` ends the session and begins one with a new id in the same process. The works stay with the old id.

After this unit:

1. A person gives `/clear`. Claude Code runs the hook with `SessionEnd`, `clear` and the old id. The hook writes a note: this session was cleared in this process.
2. Claude Code runs the hook with `SessionStart`, `clear` and the new id. The hook finds the note and tells the server with `POST /sessions/<new>/follow` that the new session follows the old one.
3. The server makes the new session the holder of the works of the old one, and answers with the list that `GET /works` gives. The hook takes the note away, tells the session its works, and tells the terminal the work that the session holds.

What holds from before and is not opened here: the server decides who holds a work, and the computer keeps no copy of the record; the work of another session is taken over for the words of a person; the hook has 10 seconds, waits 2 for the companion, 5 for the server and 1 for the program of the terminal.

An earlier set of commands passed works on at `/clear` already. "The earlier commands" are these. "The filed design of the leaving" is `units/filed/2026-12-30-let-go-of-the-works-of-a-left-session/design.md`, "the filed design of the telling" is `units/filed/2026-12-30-tell-a-session-its-works/design.md`, and "the filed design of the taking over" is `units/filed/2026-12-30-take-over-a-work/design.md`. S is the session that is cleared, R the one after it and U the one after R.

The levels are the architecture level, for what the computer keeps and what the server decides, the code level, and the content level, for the lines that a session reads.

## Decisions

### Each `/clear` passes the works on

Reason: `/clear` is typed in a window that goes on with the same work in most cases. The earlier commands decided it so and for this reason.

Rejected, as the earlier commands did:

- To name the works to the new session and wait for a word of the person. It is one more word for each `/clear`.
- To let go of the works at `/clear`. Any session can then claim them before the one that goes on.

Cost, taken over from there: a session that begins something else after `/clear` holds works that it will not do, and a cleared session that is resumed finds its works with another one. The first line of the reminder says where the works come from, so that such a session can give them back.

### The hook of the end keeps the id, and the hook of the start finds it

The start hook has to know the id of S. In a trial its input had the fields `session_id`, `transcript_path`, `cwd`, `hook_event_name` and `source`, and neither these nor the variables of the environment named S.

| Way | Kept on the computer | The hook of the end did not run | A number of a process is used again | Verdict |
| --- | --- | --- | --- | --- |
| The input or the environment of the start | Nothing | Without effect | Without effect | Not there |
| The hook of the end writes a note at `clear` | The id of S and its process, from the end to the answer of the server | The start finds no note and says so | The note names the begin of the process too | Taken |
| The hook of the start writes the id of each session, and reads the one before | An id for each open window, as long as it lives | Without effect | The same | Rejected |
| The companion keeps the id | The same, in a process | Without effect | Without effect | Rejected |
| The hook of the end tells the server, and the start asks it | Nothing | The start finds nothing | The server would have to get the process | Rejected |
| The file of the new conversation | Nothing of `hivemind` | Without effect | Without effect | Rejected |

Reason for the note of the end: it is there when it is needed and at no other time. In the trials Claude Code ran the hook of the end to its end, or until its `timeout`, before it began the one of the start, so the note is written when the start looks for it. When Claude Code began both at once, the start would find no note, say so, and the next `/clear` would name S.

Reasons against the others:

- An id written at each start, as the earlier commands had it, needs a file for each window all day. It works without the entry under `SessionEnd`, which `hivemind hook add` has put in since the last unit. The earlier commands had to order the writing of both hooks, which changed the same file 105 milliseconds apart.
- The companion is missing when it was killed or did not begin, and has no way to be asked.
- A request at the end makes the person wait twice at each `/clear`, and a request that got lost there has nothing that repeats it.
- The file of the new conversation holds the id of the earlier session in a trial, in rows that no documentation names and that are written after the first prompt. The start hook runs before.

Cost: the filed design of the leaving kept nothing on the computer. That holds for a leaving on. The note of `clear` is the exception, and the model below is there for it.

### One file for each cleared session, and it goes when the server took or refused it

A note is a file in `~/.hivemind/cleared` with the mode 600. Its name has the number and the begin of the process, as the lock of a companion has, and the id of the session. It holds the process with the boot of the computer, as the record of a work has it.

| Question | Answer |
| --- | --- |
| Two `/clear` in a row, the second before the first start is done | S has a note and R gets one beside it. The start of U names both. In the trials Claude Code ran the end of R while the start hook of R still waited, and ended that hook with the signal 15 after it |
| The first start hook gets its answer after R was cleared | It takes away the note of S, which it named, and not that of R |
| Two windows are cleared at one moment | Each has notes with its own process. In a trial with two sessions the four runs of the hook had the two processes apart |
| The number of a process is used again | The begin and the boot differ, so the note is not of this process |
| The hook of the end was cut off or is not in the settings | No note. The start says that it has none |
| The process ended before the start | The note stays for a process that is gone. The next start after `/clear` on the computer takes it away |
| The server did not take the following, and did not refuse it with 409 | The note stays, and the next `/clear` in the window names S too |
| The server refused the following with 409 | The notes of the sessions that it named go. "After 409 the notes go" says why |
| More than 50 notes are there for the window | The following names the 50 sessions cleared last. "A following names at most 50 sessions" says what becomes of the others |
| S is resumed and cleared once more in the window while the hook of R waits for its answer | S has a new note under the same name. The hook of R takes away only the notes that it read, so the new one stays and U names S |
| R is cleared before its start hook looked for notes | That hook names S alone and leaves the note of R. Nothing but a `/clear` after its start can have written it, because the id is new |
| The hook of the end is ended while it writes | The file has a name that says its process, so it goes when that process is gone |
| S is resumed, in this window or in another one | The start of S takes its note away, before anything else. S goes on and keeps what it holds |

Reason for a file each: no hook changes what another one wrote, so none needs a lock, and none waits for one. Reason for the stay until the answer: a start hook can be ended at any moment, and then nobody reads what it would have said.

A limit in time in the place of the last row was weighed: a note that counts for a minute needs no look at the start of S. It would drop the works after a server was away for longer, and it goes by the clock what the start of S says for certain.

Which session was cleared last, and whether a note is still the one that a hook read, is told by the time at which its file was last changed. Reason: the file system keeps that time, so the note holds nothing beside the session and its process.

Rejected: one file for a window with a list of ids. Two hooks change it at the same moment, and the later one writes over the other.

Cost:

- A note that was not taken stays as long as the window lives, and longer when no `/clear` comes on the computer. It holds an id and nothing of a work.
- When the server did not take the following, and the person changes to a session X in the same window with `/resume` and clears that one, the session after X gets the works of S too. They come from the same window and nobody is at them.
- When the note of R could not be written and one of S is still there, U names S alone and nobody is told of R. It needs a disk that fails between two `/clear`.
- A session that is open at two terminals under one id and is cleared at one of them passes its works on, although it goes on at the other. The filed design of the leaving took the same cost.
- When the note of a session that starts again cannot be taken away, nobody is told, and a later following can name that session although it goes on. It needs a disk that fails.
- When S is resumed in the seconds in which a following that names it is on its way, the works pass on although S runs again. S is refused at its next command and asks its person.

### One request passes the works on and brings the list

`POST /sessions/<later>/follow` with `{"earlier":["<id>", …]}`. The answer is the one to `GET /works` for the later session.

Reason: the reminder has to say what R holds after the passing on. With a second request the start waits for two answers, and the 5 seconds have to be shared by both also when all goes well. With one, a `/clear` waits as long as each other start.

Reason for the later session in the path: it is the one that asks and that the answer speaks of, and there can be several earlier ones. Reason for a word of its own beside `leave` and not a command under `/works/`: it names no work.

When the answer gives no list, the hook asks with `GET /works` in what is left of the 5 seconds. So a server that does not know the request costs the time of one short answer, and the session is still told what it holds. After a server that never answered nothing is left, and the works are told as not read.

| Wait at a start after `/clear` | At most |
| --- | --- |
| The companion begins | 2 seconds |
| The following, and `GET /works` after it when it gave no list | 5 seconds together |
| The program of the terminal | 1 second |

The 8 seconds stand within the 10 that Claude Code gives the hook. The start of a session that begins without `/clear` is as before.

The terminal is told from the list that the hook has, whichever of the two requests brought it. Reason: a session that got its works by the following holds one as much as a session that found it with `GET /works`, and a terminal that was told from the second alone would show no work after each `/clear` that went well.

What the person has to mend is told from the answer to `GET /works` alone. Reason: the settings, the key and the address are the same for both requests, so what is wrong with them shows in the second too, and a notice from each would stand there twice.

Rejected:

- `204`, and `GET /works` after it. Two requests at each `/clear`.
- `GET /works` first and the following in a process that lives on. The reminder would tell that the session holds nothing, which is false a moment later.
- An `earlier` in the query of `GET /works`. A request that reads would write, and a server from before this unit would pass over it without a word.

### All earlier sessions in one request, which the server does in one act

Reason: a following that the computer gave up can take effect after the one of the next `/clear`. Say that the start of R sent "R follows S" and was ended, and U sends its own.

| How U says it | "R follows S" takes effect late | Who holds the work of S |
| --- | --- | --- |
| "U follows S and R", in one act | Before it: R holds the work, and it passes on to U. After it: S holds nothing, and nothing moves | U |
| "U follows R" and then "U follows S", each in an act | Between the two | R, which nothing runs, and U was told that it holds the works |

The model shows both.

### A following names at most 50 sessions

A following names the 50 sessions of the window that were cleared last. The notes of the others stay, whatever the answer is.

Reason: a server has to do the following in one act within 4 seconds, and a list without a limit gives it no size to hold that for. A window gets to more than 50 notes only when 50 followings in a row were neither taken nor refused, such as while the server was away. Those cleared last are named because the person who goes on is most likely to go on with their work.

What becomes of the others:

- The next session after `/clear` names them once the 50 are gone, with an answer that takes or refuses them. So after a server came back, each `/clear` clears away up to 50 notes, and each request has at most 50 names.
- They go at the latest at a start after `/clear` on the computer after their process ended, like each other note.

Rejected:

- To take the notes of the others away. It would drop their works without a word, and the list of the next `/clear` has room for them.
- To send several followings at one start. The start of a session would wait for each, and a following is one act for the reason in the section above.

Cost: the reminder does not speak of the others, and the session that names them is told of them. With more notes than the limit, a following that the computer gave up and that takes effect after the answer to the one of the next `/clear` can leave a work with a session that nobody names any more. It needs more than 50 notes and an act that is late by a whole `/clear`. The model leaves the limit out.

### After 409 the notes go

After an answer with 409 the hook takes away the notes of the sessions that the following named, as after one that was taken. The session is told that the works were not passed on, and how it takes them over for the words of a person.

Reason: a refusal comes from which computer a session is tied to and from the identifier of a work, and neither changes when it is asked again. The server refuses a following as a whole. So a note that stayed would have each later following of the window refused, with the works of the sessions that were cleared after it.

The hook takes them away after the `GET /works` that follows, and not when the refusal arrives. Reason: a hook that is ended while it waits for the works has told nobody. The next session then names them again, is refused, and is told.

Rejected: a second request that names the session cleared last alone. The start of a session would wait for one more answer.

Cost:

- One refused session among several keeps the works of the others from passing on with it. The later session is told the names of all.
- When R is cleared while its following is being refused, and the hook of R lives on, nobody who goes on is told of S. `hivemind work list` still shows who holds the work.

After each other end of a following without a full list, which is 404, another status, no answer, or places that were not read, the notes stay. Such an end can be another one the next time.

### It can be sent again, and the server gives it up after 4 seconds

What is passed on is what the earlier sessions hold when the request arrives. So a second one like the first moves nothing more, and the next `/clear` can name S again without harm.

The hook sends a following once and does not try again in the same start. A server gives it up before the 5 seconds of the computer and undoes what it began, as with a leaving.

### Who may pass on what

| What | Who sees to it |
| --- | --- |
| Both sessions are of the computer of the key | The server, by the tie of a session to a computer. It refuses with 409 when one is tied to another computer, or when an earlier one holds a work and is tied to none |
| No session is one that was started for a handed-over work | The computer keeps no note of one, and the server refuses with 409 a session that the identifier of a work names |
| The later session follows the earlier one after `/clear` | The computer alone. The server has its word for it, as it has it for the name of the session in each command |

Reason: a session that can write as another one of its computer is there today. Whoever can read the key can send `claim` with words that nobody said. The following adds no more than that, and it stays within one computer, while a taking over can reach a work of another person.

It does not become a way around the words of a person. No command sends it, no text that a session reads names it, and the record keeps it as a change of its own kind with both sessions. A session that runs `hivemind hook run` itself with made-up inputs could pass works of its computer on to itself. That cannot be kept from a program of the same person, and the record shows it.

The works of a session that was started for a work stay with it at `/clear`. Reason: the server knows it by the identifier of its work, its watcher tells the end of the process, and the end of the work comes as a step that the new session cannot tell under its own id. The filed design of the leaving left such a session out for the same reason. The session after it is told that no note is kept of such a one.

A work that was handed over and that S claimed or took over is passed on like each other one. In the server that is built, a hold counts as over while another session holds the work, and that holds with R as with S.

### Only `/clear`, only for a session that a person opened

| What happens | What Claude Code says, as the trials saw it | Passed on |
| --- | --- | --- |
| `/clear`, `/new`, `/reset` | An end `clear`, and a start `clear` with a new id in the same process | Yes |
| `/clear` while an answer is awaited, or before the first prompt | The same | Yes |
| `/branch`, which stays in the process | An end `resume`, and a start `fork` with a new id | No |
| `--resume` with `--fork-session` | A start `fork` with a new id in another process | No |
| `/resume` of the cleared session in the same process | An end `resume` of R, and a start `resume` of S | No. S gets nothing back |
| `--resume` of the cleared session in another process | A start `resume` with the id of S | No |
| A compaction | A start `compact` with the same id, by the documentation | No. The id is the same |
| A session that no person opened, or one in the cloud | Not tried | No. The hook keeps nothing for it |

Reason: a branch leaves the first session as it is, and both can go on. Of the ends, `clear` alone says that the window goes on without the session.

Passing the works back when a person returns from R to S in the same window would need a rule for what R did meanwhile. The earlier commands took the cost that S does not get them back, and so does this unit.

`remind` as `false` turns off what a session reads, and not what is told to the server, as with a leaving. The works then pass on without a text, also when that failed. `take` is about work that comes from the web. Neither turns the following off.

### What the later session is told

| What came | First line | Under it | The note |
| --- | --- | --- | --- |
| A list, every place read, R holds something | It follows S, and holds the works that S held | T and the list | Goes |
| A list, every place read, R holds nothing | None | T and the list | Goes |
| A list with places in `notRead` | It is not known whether the works were passed on | T and the list, with the line on the places | Stays |
| 404 | The works were not passed on | T and the list of `GET /works` | Stays |
| 409 | The works were not passed on | T and the list of `GET /works` | Goes |
| Another answer, or a closed connection | It is not known | T and the list of `GET /works`, or the line for works that were not read | Stays |
| No answer within 5 seconds | It is not known | The line for works that were not read | Stays |
| Settings that cannot be used | The works were not passed on | The line for works that were not read | Stays |
| No settings file, no key | None. No command of this computer reached a server | The line for works that were not read | Stays |
| The hook does not know the id of the later session | None. No command of that session can take a work over | The line for works that were not read | Stays |
| No note | `hivemind` has no note of the session before | T and the list of `GET /works` | |

The texts, with the cause as the sentence that a command has for it:

- ``This session follows f06b9564 after `/clear`, and holds the works that f06b9564 held.``
- ``This session follows f06b9564 after `/clear`, and it is not known whether the works of f06b9564 were passed on to it. <cause> When the person asks here by its name for a work that `hivemind work list` gives to f06b9564, `hivemind work claim` with `--said` takes it over.``
- The same with ``and the works of f06b9564 were not passed on to it`` after 404, after 409 and when nothing was sent.
- ``This session follows another one after `/clear`. hivemind has no note of that one, and its works were not passed on. A note is kept when `hivemind hook add` has put the hook at the end of a session too, and none is kept of a session that hivemind started for a work. When the person asks here for a work by its name, `hivemind work claim` with `--said` takes it over.``

Reason for the eight characters: `hivemind work list` prints the holder of a work with them, so the session can tell which works were those of S. Reason for the words of a person after a failure: the taking over is the one way to the work of another session, and the filed design of the taking over names it for the time after `/clear`. The hook gives the session no other way, since a command that passes works on would be one that needs no person.

404 is told, while a leaving passes over it. Reason: at a leaving a person would read under "failed" what nobody can change. Here the session reads it, and it is about to be refused on a work that it knows from its folder or its person.

The end hook says nothing when it could not write the note. Reason: the start says a moment later that there is none, and a line under "error" at each `/clear` would say it twice. Cost: the cause, such as a full disk, is not named.

### That works were not passed on is told once

R is told so at its start after `/clear`, and at no later start, also when its conversation was shortened or it is resumed while S still holds the works. The session after R is told of S again only while the note of S is there, because its own following then names S. After 409 the note is gone, and no later session is told.

Reason: the holder stays in sight without the line. `hivemind work list` names S, and a claim of R is refused and names the holder too.

Rejected: to tell it at each start in that window while the note stays. The note says in which window S was, and not which session followed it. A session to which the person changed with `/resume` would read the line too, or the note would have to name R as well.

Cost: a shortened conversation can have lost the line, and R then learns it at its next command or from the list.

### What the record shows

The server keeps with each work that S held that it was passed on, from S to R and when. The earlier commands wrote such a change with the later session as the one that acted. A taking over keeps the words of a person, and a passing on has none, so the two are kept apart.

A work that is done stays with S, so that a second `complete` of S is answered as before. A work that was let go of when the person left S is open and stays so.

### Two things at the same moment

| Beside the following of R that names S | What holds afterwards |
| --- | --- |
| Another session takes a work of S over | It holds the work in both orders. The following moves only what S still holds |
| R claims the work of S with the words of its person, after the hook gave the following up | R holds it in both orders |
| R gives a work back, and the following takes effect late | The work is open and stays so, because S does not hold it |
| A command of S that was on its way | A claim that arrives after the following holds the work for S. It is there until the person asks for it |
| R is cleared | See the notes and the model |
| The person leaves R while its start waits | The leaving lets go of what R holds. When the following did not take effect before it, the works stay with S, or pass on to R after it. In a trial `/exit` ended the start hook with the signal 15 before the hook of the end began |

Cost of the last row: such a work stays held by a session that is gone, and nobody is told. It is the case of a person who gives `/clear` and `/exit` within the time of one answer, or who leaves a session to which the works were not passed on. Without this unit it is so after each `/clear`. A leaving that names the noted sessions too would close it, and is a change of the leaving.

### A model of the notes, and no proof

`models/following.qnt` has one window with a session that is cleared and the two that follow it, their start hooks, the notes, the requests on their way, one work and its holder. A hook can be ended at any point. A request can be lost, refused, taken at any time or taken after its hook is gone, and a hook can give up before or after it was taken. The first session can be resumed in another window.

Reason: the filed design of the leaving says that a note on the computer needs one, because a note, a start and a request can come in many orders.

| Promise | The safeguard whose absence breaks it |
| --- | --- |
| `keepsTheWorkInReach`: the work is held by the session of the window, or its holder has a note that the next `/clear` finds, or a later session was told that it was refused, or its holder goes on elsewhere | A note for each session (`keepsOneNote`), the stay of the note until the answer (`takesTheNoteOutBeforeTheAnswer`), taking away only what was named (`takesOutEachNote`), one request for all (`namesEachInARequestOfItsOwn`), leaving a note of the later session itself (`takesOutTheNoteOfTheLaterSession`) |
| `saysPassedOnOnlyWhenItWas`: no hook says that it passed on a work which an earlier session still holds | One request for all (`namesEachInARequestOfItsOwn`) |
| `takesNothingFromASessionThatGoesOn`: a session that was resumed keeps its work | The start of a session takes its note away (`keepsTheNoteOfASessionThatStarts`) |
| `namesNoRefusedSessionAgain`: no note is there for a session of which a later one was told that it was refused | The notes go after a refusal (`keepsTheNotesAfterARefusal`) |

Each safeguard is a constant, and a run for each ends in the broken state. TLC went through all 670 states of `asBuilt` and found no promise broken. The runs and searches are in the job `model` of the checks.

What it takes as given: the hook of the end is done with its note before the start begins, as the trials saw it, and nobody resumes the first session in the seconds in which a request that names it is on its way. That a hook takes the notes away and tells what became of them is one step in it. What it leaves out: the leaving, claims, several works and places, the limit of 50 names, a session that is cleared a second time, and a second window, whose notes have another process.

A proof is for a function of numbers and choices whose every value counts. There is none here.

### A server and a program of different ages

| Program | Server | What happens |
| --- | --- | --- |
| Before this unit | Any | As today: the session after `/clear` holds nothing |
| With this unit, the hook at the start alone | Any | No note. The session after `/clear` is told so, with `hivemind hook add` |
| With this unit | Knows no following and answers 404 | The works stay with S. The session is told that and what it holds, and the note stays |
| With this unit | Knows no following and answers with another status, such as 403 | The same, and the line says that it is not known |
| With this unit | Knows followings | As above |

The server that is built answers 403 to an address that it does not know, read in its code. Nothing breaks when the program comes first: the reminder has one line more after `/clear`. 403 is not taken like 404, for the reason in the filed design of the leaving.

A person who goes back to an older program leaves notes behind that nothing reads. They hold ids alone.

## What the server has to build

The contract is in `specs/requests-to-the-server/spec.md` of this unit, under "What a server does when a session follows a cleared one". For the one server that is built, read in its functions and its code:

| What | What is there | What is missing |
| --- | --- | --- |
| `POST /sessions/<session>/follow` with `{"earlier":[…]}` | The check of the key and of the form of a session. An open unit adds the first address under `/sessions/` | The address, and the check of a list of 1 to 50 names |
| To pass on in one act | The record that it uses has a function that passes the works of one session on to a later one in one statement, keeps the change with both, leaves works that are done, and refuses without a later session | It takes one earlier session. For several, all calls have to stand in one transaction that no other following of these sessions comes between, or it needs a function for a list. The record does not promise the function to this server, so it has to be promised first |
| To refuse what is not of this computer | The tie of a session to a computer, and the comparison of the two | The refusal with 409 for the later session and each earlier one, and for an earlier one that holds a work and has no tie |
| To refuse a session that is named by the identifier of a work | The server knows such a session from its holds | The refusal with 409, before anything is passed on |
| To tie the later session | The first command of a session does it | The same here |
| To keep 409 for what it would refuse again | The two refusals above | Another status for what can pass, because the computer names the sessions no more after 409 |
| The sign of the later session | Each command ends with it | The same here, and none for an earlier one |
| The answer | The function that gives the three lists for `GET /works` | To give it in the same transaction, after the passing on |
| To give up before the 5 seconds of the computer | A limit of 4 seconds for a leaving, in the open unit | The same limit here |
| Each place of the person | One place is built | With works by organisation, one act for each place, and `notRead` for one that failed |
| 404 for an address that it does not know | 403 | Nothing that this unit needs |

The server unit has to weigh a model for its side: two followings and a taking over at the same moment.

## What later units need

| Unit | What is ready after this one |
| --- | --- |
| A leaving that lets go of what was not passed on | The notes of the window, which the hook of the end can read |

## Details

### The modules

| Module | What it gets |
| --- | --- |
| `input_of_a_hook` | An end by `/clear`, and a start by `/clear` |
| `cleared_sessions` | New. Writes, finds and takes away notes, and gives the 50 written last. Knows no server |
| `following` | New. Sends the following, and says what became of it: the first line, the notes that go, and the works, which it reads with `GET /works` in the time that is left when the following gave none |
| `requests` | A `POST` with the 5 seconds of a hook, which the leaving and the following share |
| `record_of_works` | The body of a following. The answer has the form that it reads |
| `own_folder` | The name that a file gets when it is written whole, for a note that was not |
| `session_of_a_command` | The id of the session alone, for the start that takes its own notes away |
| `reminder` | The first line, in the four forms |
| `main` | The end: the note. A start after `/clear`: the companion, the following, `GET /works` when that gave no list, the reminder. Any other start: the notes of the session itself go, then as before |

### The `README.md`

- "What a session is told at its start": the works pass on after `/clear`, and what is told when they were not.
- "What happens to the works when you leave a session": the sentence on `/clear`.
- "Taking a work over from another session": the sentence that sends the reader there after each `/clear` is for a passing on that failed.
- What is kept on the computer: `~/.hivemind/cleared`. What leaves it: the id of the session before, at `/clear`.
- "Checks": the model.

## How it is to be checked

- The scenarios, with a server, settings and processes of the test. No test starts Claude Code.
- The model, in the job `model`.
- With Claude Code at a terminal and a server of the trial that keeps works and knows followings, as the second table of the next section has it.
- With a model, still to be done: what a session does with each first line.
- Still to be done: the time from `/clear` to the prompt with the server that is built, once after a rest of 10 minutes and once right after.

## What the trials showed

Claude Code 2.1.358 on macOS, on 2026-12-30, with a folder of settings of its own, a hook of the trial that wrote its input, its variables and its times, and in the place of the model a program that answered each prompt with one word. No part of `hivemind` took part, and each case ran once unless a number stands there.

| What was done | What was seen |
| --- | --- |
| `/clear` after an answer (more than 5 times), before the first prompt, and while an answer was awaited | `SessionEnd` with `clear` and the old id, and 80 to 190 milliseconds later `SessionStart` with `clear` and a new id. The same `CLAUDE_PID` and `CLAUDE_CODE_SESSION_ATTENDED=1` in both |
| `/new` and `/reset` | The same as `/clear` |
| The input and the variables of the start | No name of the earlier session |
| A hook of the end of 3 seconds | The start hook began 0.1 to 0.2 seconds after it ended |
| A hook of the end of 9 seconds with the `timeout` 4 | It did not run to its end, and the start hook began 4 seconds after it |
| No hook at the end | The start hook ran as before |
| A second `/clear` while the start hook of the first waited, twice | The hook of the end ran for the session in between. In the run that looked for it, the waiting hook got the signal 15 after that, 26 milliseconds later. Then the start of the third began |
| A second `/clear` while the hook of the first end waited | Both ends and both starts ran one after the other |
| `/exit` while the start hook after `/clear` waited, twice | The hook of the end ran with the new id. In the run that looked for it, the waiting hook had got the signal 15 before |
| The terminal closed while the hook of the end waited at `/clear` | That hook ran to its end, and the start hook after it. No further end was seen |
| Two sessions cleared at one moment | Two ends and two starts, each pair with its own process |
| `/clear` and then `/resume` of the first session | An end `resume` of the later one and a start `resume` of the first, in the same process |
| `/clear` and then `--resume` of the first in another terminal | A start `resume` with the first id and another process, while the later session went on |
| `/branch`, and `--resume` with `--fork-session` | An end `resume` and a start `fork` in the same process, and a start `fork` in another one |
| A hook of the end that failed at `/clear` | The terminal showed its line after `SessionEnd hook error:` |
| `/rewind` after `/clear` | The menu has the earlier session as an entry that names `/resume` and its id. It was not chosen |

The built program was then tried in the same way, each case once, with a server of the trial that keeps works and knows followings. S held the works at its start. What the session was told was read in the requests to the program in the place of the model.

| What was done | What was seen |
| --- | --- |
| `/clear` with one held work | One following that names S and no `GET /works`. The session read the line on S and the work, the terminal was told the work again, and no note was left |
| The same with two held works | Both passed on. The terminal was told nothing, as at each start with several works |
| Two `/clear` within a second, while the server took 3 seconds for each following | The following of R named S, and that of U named S and R 1 second later. U held the work in the end and read the line on both |
| 409 to the following of R, then a second `/clear` | R read that the works were not passed on, with the taking over by name, and the terminal was told that there is no work. U named R alone and read no line. S held the work |
| 404 to the following of R, then a second `/clear` | R read the same with 404. U named S and R, and held the work |
| No answer to the following of R, then a second `/clear` | R read that it is not known, and that its works were not read, and the terminal was told nothing. U named S and R, and held the work |
| 404 to the following of R, then `/resume` of S in the same window | The note of S was gone, and S read that it holds its work |

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `cleared_sessions` knows which session was cleared where, `requests` tells the server, `reminder` says it | "A note that cannot be written", "The server does not take it" |
| Code | Are different reasons to change kept apart? | What Claude Code calls an end or a start is in one module, and what follows from it in another | "Other ends", "Other starts" |
| Code | Are external values kept apart? | A file in the folder that is no note counts as none, and an answer of another form as no list | "Another file in the folder", "Other answers" |
| Code | Does success also hold on the combined path? | The end and the start run one after the other for one process, and the following shares its time with `GET /works` | "One `/clear` after the other", "A following that is refused late" |
| Architecture | Who owns the data and the rules? | The server owns who holds a work. The computer owns which session follows which. When both differ, such as after a taking over, the server wins | "A session that held nothing", "The session after `/clear`" |
| Architecture | Do the dependencies point in the intended direction? | The hook knows the notes and the record. The companion, the watcher and the commands know neither note nor following | "The commands while a note is there" |
| Architecture | What is compatible? | The table under "A server and a program of different ages" | "The server does not take it", "No note" |
| Architecture | How far does a partial failure reach? | The works stay with the earlier session, which is what holds without this unit, and the next `/clear` tries again | "Followings that were neither taken nor refused", "A following that was refused", "A second `/clear` while the first start waits" |
| Architecture | Is something of its own put right in silence? | No. What was not passed on is told at that start, and a later passing on is told as such | "Works that were not passed on are told as such" |
| Content | Does a message say what happened, what it means and what to do? | Each first line does, in this order | "The server does not take it", "No note" |
| Content | Which words does the text use? | "Follows" of a session and "passed on" of a work, in the spec, the contract and the reminder. "Taken over" is kept for the words of a person | "A session that held a work" |

## Risks

- The documentation gives neither the order of the two hooks at `/clear` nor that the process stays. When a later version begins the start first, the session is told that there is no note.
- `CLAUDE_PID`, `CLAUDE_CODE_SESSION_ATTENDED` and `CLAUDE_CODE_SESSION_ID` are not documented for hooks. The hook has this risk from before.
- A model can take the line on a work that was not passed on for a leave to claim it. The server asks for the name of the work in the words of a person.

## Not verified

- No request was sent to a real server, and the time of a following there is not known. What stands here of the server was read in its functions and its code.
- What a model does with the first lines was not tried. The program in the place of the model answered one word.
- A session through a bridge, one that no person opened and a compaction were not tried.
- Whether Claude Code lets a person end a start hook in another way, such as with Escape, was not tried. The note stays then, as after each other end of the hook.
- The entry of `/rewind` that goes back to the cleared session was seen and not chosen. By its text it is a `/resume`.
- Nothing was tried with Claude Code on Linux. The scenarios run there in the checks.

## Scenario review

22 requirements with 71 scenarios were searched by one run, which read them and ran nothing. It returned 96 clauses, 23 of them not shown or shown in part, and 4 behaviors.

After the limit of 50 names, the taking away after 409 and the telling of the terminal were written, a second run searched the 8 requirements that they change, with 35 scenarios. These are "The server is told which session follows a cleared one", "A following names at most 50 sessions", "A note stays until the server took or refused the following", "The works are read also when the following gave no list" and "The settings of the telling and of the taking change nothing of a following" of `following-a-cleared-session`, both added ones of `requests-to-the-server`, and the one of `hook-of-claude-code`. It returned 53 clauses, 14 of them not shown or shown in part, and 1 behavior.

Ended: 2026-12-29T23:02:21Z

Ended: 2026-12-30T01:35:54Z

Cut:

- "The works of a cleared session pass on to the one that follows it" of `following-a-cleared-session`: split into "The server is told which session follows a cleared one" and "A session is told where the works come from that passed on to it", because what the server gets and what the session reads are two behaviors. "A session after `/clear`" was written for the first, and "Two sessions of which one held a work" for the second
- "A note counts for its own process alone": "The notes of a process that is gone are taken away" is split off, with "Notes that were left behind" and "Nothing to follow". "The process of a note is gone" was reworded to "The number of a process that is gone"
- "Works that were not passed on are told as such": "The works are read also when the following gave no list" is split off, with "An answer without a list" and "No answer". "The server does not take it" and "A server that cannot be reached" were reworded to show the line alone
- The other requirements of `following-a-cleared-session` and the added ones of `requests-to-the-server` stayed as they were written
- The modified requirements stayed whole, with each scenario of the main specs under its name. "The session after `/clear`" of `telling-a-session-its-works` was reworded, because what it shows is what changes
- Before the second search: "A note stays until the server took the following" was renamed to "A note stays until the server took or refused the following", and "Followings that were not taken" to "Followings that were neither taken nor refused", because 409 is treated in a way of its own. "A following that was refused", "A refusal after the second `/clear`" and "The hook is ended after a refusal" were written for it, and "A following names at most 50 sessions" is a requirement of its own with "51 notes" and "50 notes"
- Before the second search: "The terminal shows the work that passed on", "A key that the server does not take" and "Each wait after `/clear` is long" were written for the terminal and for the notice for the person, and "More sessions were cleared than a following names" and "A refused session is cleared once more" of `requests-to-the-server` for the limit and for 409. The second sorting gave the last one the name "An earlier session is cleared once more"

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The start of R takes away the note that a `/clear` of R has just written, and the works stay with R | "After `/clear` it leaves a note of the session itself", new, from the proposal, by which the last of two sessions holds the works. The sentence before had asked for the taking away | "A second `/clear` before the first start looked for notes", and `takesOutTheNoteOfTheLaterSession` of the model |
| A half-written file stays in the folder for good | "and also a note that was not written whole", new, from the proposal, by which a file goes with the next `/clear` after its process is gone | "A note that was not written whole" |
| Whose note it is, which process it names, and that it holds nothing else | | "What a note holds" |
| No request when the note could not be written | | "A note that cannot be written" |
| Starts of a cleared session with another source than `resume` | | "The earlier conversation is resumed" |
| A following without a list and then no list either | | "Neither answer gives a list" |
| The condition that the person asks for the work by its name | | "The server does not take it" |
| What the line without a note says | | "No note" |
| No following from the companion and from the commands that tell a step | | "Commands and a companion while a note is there" |
| What an end with `clear` leaves, with a companion and in the folders | | "An end by `/clear`" of `leaving-a-session` |
| The later session among the earlier ones | | "The later session is cleared before its following" of `requests-to-the-server` |
| A computer that holds the next following back for `Retry-After` | | "A pause that is named to a following" |
| The time in T after a following | | "The session after `/clear`" of `telling-a-session-its-works` |
| The hook of R takes away the note that a second `/clear` of S has just written, and the next session does not name S (second search) | "A note that was written anew since the hook read it, because its session was resumed and cleared once more, stays", new, from the proposal, by which each `/clear` passes the works on | "The earlier session is cleared once more meanwhile" |
| The reminder speaks of the 50 named sessions alone (second search) | | "51 notes" |
| The notes stay after 401, 403, 307, a body without a list, a closed connection and a following that was not sent (second search) | | "Followings that were neither taken nor refused" |
| The session after a hook that was ended after a refusal is told of it (second search) | | "The hook is ended after a refusal" |
| No notice for the person when the following alone gets 404 or 307 (second search) | | "A key that the server does not take" |
| No text with `remind` as `false` after 404, 409 and no answer (second search) | | "Both are off" |
| A session that is cleared once more after a list (second search) | | "An earlier session is cleared once more" of `requests-to-the-server` |
| The program of the terminal after a following that brings the list late (second search) | | "Each wait after `/clear` is long" of `hook-of-claude-code` |

Asked:

- Whether R is told again at a later start that the works of S were not passed on. No: "That works were not passed on is told once"

Dropped:

- A session that runs `hivemind hook run` with the inputs of a `/clear` passes works on: "cannot tell a program of the same person that hands it these from Claude Code" allows it, which the requirement and the proposal now say in words. The limit stands under "Who may pass on what".
- A following that names several notes, and an empty list: shown by "Followings that were neither taken nor refused" and "No note" of `following-a-cleared-session`.
- What is left of the 5 seconds: shown by "A following that is refused late" of `hook-of-claude-code`.
- No other request of the hook: shown by "An answer without a list" and "What a note holds", which count the requests.
- The key in a following: shown by "One session was cleared" of `requests-to-the-server`.
- That a session takes a work over with the words of a person: the sentence pointed to `holding-work` and was taken out.
- Second search, several notes and a note of another process: shown by "A following that was refused" and "Two terminals".
- Second search, what is left of the 5 seconds: shown by "A following that is refused late" of `hook-of-claude-code`.
- Second search, a list of at least one name: shown by "Nothing to follow".
- Second search, that the order of the names says nothing: it binds the server that reads the list, and nothing of the computer.
- Second search, that 404 and 409 differ and that no later following names a session again: shown by "A following that was refused", "Followings that were neither taken nor refused" and "An answer after the second `/clear`". The sentence of `requests-to-the-server` now says that the later session was told.
- Second search, that the notes go after a 409 and before the output: nobody can see which of the two came first, and the words were taken out.

Not searched: the 5 scenarios and the 5 sentences that the first sorting added, the scenarios that it reworded, and the scenario, the sentence and the reworded scenarios of the second one. Nor were the words on a hook that does not know its session, and "A session that is not known", which came with the building of "Works that were not passed on are told as such".
